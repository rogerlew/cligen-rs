// macOS B6 rehearsal. Require native file clones. No fallback to a 39 GiB copy.
use std::{env, ffi::CString, fs, io, os::unix::fs::MetadataExt, path::Path};
unsafe extern "C" {
    fn clonefile(src: *const i8, dst: *const i8, flags: u32) -> i32;
}
fn copy(src: &Path, dst: &Path) -> io::Result<()> {
    let m = src.symlink_metadata()?;
    if m.is_dir() {
        fs::create_dir(dst)?;
        for item in fs::read_dir(src)? {
            let item = item?;
            copy(&item.path(), &dst.join(item.file_name()))?;
        }
    } else {
        assert!(m.is_file());
        let a = CString::new(src.as_os_str().as_encoded_bytes())?;
        let b = CString::new(dst.as_os_str().as_encoded_bytes())?;
        // SAFETY: NUL-terminated paths live for the duration of clonefile.
        if unsafe { clonefile(a.as_ptr(), b.as_ptr(), 0) } != 0 {
            return Err(io::Error::last_os_error());
        }
        assert_ne!(m.ino(), dst.metadata()?.ino());
    }
    Ok(())
}
fn main() -> io::Result<()> {
    let args: Vec<_> = env::args().collect();
    let (from, to) = (Path::new(&args[1]), Path::new(&args[2]));
    assert!(!to.starts_with(from));
    fs::create_dir(to)?;
    for d in ["objects", "releases", "current.json"] {
        copy(&from.join(d), &to.join(d))?;
    }
    Ok(())
}
