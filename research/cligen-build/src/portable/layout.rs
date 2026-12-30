//! Guard the boundary of an immutable snapshot, including files outside the index.
use super::*;
use std::collections::HashSet;

pub fn check(root: &Path, entries: &[Entry], indexes: impl Iterator<Item = String>) -> Result<()> {
    let mut files: HashSet<PathBuf> = entries.iter().map(|e| PathBuf::from(&e.path)).collect();
    files.extend(indexes.map(PathBuf::from));
    files.insert("snapshot.json".into());
    let mut dirs = vec![root.to_owned()];
    while let Some(dir) = dirs.pop() {
        for path in fs::read_dir(dir)? {
            let item = path?;
            let kind = item.file_type()?;
            let full = item.path();
            let name = full.strip_prefix(root)?;
            if kind.is_dir() {
                dirs.push(full);
                continue;
            }
            ensure!(
                kind.is_file() && files.remove(name),
                "unexpected or linked path {}",
                name.display()
            );
        }
    }
    ensure!(files.is_empty(), "missing indexed files: {files:?}");
    Ok(())
}
