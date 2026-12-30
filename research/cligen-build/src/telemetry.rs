//! Sample logical bytes for the active run. Never traverse older stores or follow links.
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::Duration,
};

fn bytes(path: &Path) -> u64 {
    let Ok(meta) = path.symlink_metadata() else {
        return 0;
    };
    if meta.is_file() {
        return meta.len();
    }
    if !meta.is_dir() {
        return 0;
    }
    std::fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| bytes(&e.path()))
        .sum()
}

pub struct Monitor {
    stop: mpsc::Sender<()>,
    thread: thread::JoinHandle<u64>,
}
impl Monitor {
    pub fn start(paths: Vec<PathBuf>) -> Self {
        let (stop, rx) = mpsc::channel();
        let thread = thread::spawn(move || {
            let used = || paths.iter().map(|p| bytes(p)).sum::<u64>();
            let mut peak = used();
            while matches!(
                rx.recv_timeout(Duration::from_millis(20)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ) {
                peak = peak.max(used());
            }
            peak.max(used())
        });
        Self { stop, thread }
    }
    pub fn record(self, report: &mut Value) {
        let _ = self.stop.send(());
        report["resources"]["sampled_peak_working_bytes"] = json!(self.thread.join().ok());
        report["resources"]["parent_peak_rss_bytes"] = json!(rss(libc::RUSAGE_SELF));
        report["resources"]["largest_child_peak_rss_bytes"] = json!(rss(libc::RUSAGE_CHILDREN));
    }
}
fn rss(who: libc::c_int) -> Option<u64> {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
    // SAFETY: getrusage initializes the full structure on a successful return.
    let peak = unsafe {
        if libc::getrusage(who, usage.as_mut_ptr()) != 0 {
            return None;
        }
        usage.assume_init().ru_maxrss
    };
    let scale = if cfg!(target_os = "macos") { 1 } else { 1024 };
    Some(peak as u64 * scale)
}
