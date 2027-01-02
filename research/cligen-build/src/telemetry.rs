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
    thread: thread::JoinHandle<(u64, u64)>,
}
impl Monitor {
    pub fn start(paths: Vec<PathBuf>) -> Self {
        let (stop, rx) = mpsc::channel();
        let thread = thread::spawn(move || {
            let mut peak = 0;
            let mut temp = 0;
            let mut sample = || {
                let working = bytes(&paths[0]);
                temp = temp.max(working);
                peak = peak.max(working + paths[1..].iter().map(|p| bytes(p)).sum::<u64>());
            };
            sample();
            while matches!(
                rx.recv_timeout(Duration::from_millis(5)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ) {
                sample();
            }
            sample();
            (peak, temp)
        });
        Self { stop, thread }
    }
    pub fn record(self, report: &mut Value) {
        let _ = self.stop.send(());
        if let Ok((peak, temp)) = self.thread.join() {
            report["resources"]["sampled_peak_working_bytes"] = json!(peak);
            report["resources"]["sampled_peak_temp_bytes"] = json!(temp);
        }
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
