//! B0 hashes an explicit allowlist of local observations and migration evidence.
//! Run from the repository root. Paths in the resulting index are repo-relative.
use anyhow::{Result, ensure};
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{fs, io, path::Path};

fn collect(root: &Path, files: &mut Vec<String>) -> Result<()> {
    if root.is_dir() {
        for entry in fs::read_dir(root)? {
            let child = entry?.path();
            if child.file_name().unwrap() == ".DS_Store" {
                continue;
            }
            // Directory mounts must be named explicitly in the allowlist.
            ensure!(!(child.is_symlink() && child.is_dir()), "mount {child:?}");
            collect(&child, files)?;
        }
    } else {
        ensure!(root.is_file(), "missing {root:?}");
        let name = root.to_str().unwrap();
        ensure!(!name.contains(['\t', '\n']));
        files.push(name.to_string());
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut jobs = Vec::new();
    for line in io::stdin().lines() {
        let line = line?;
        let mut fields = line.split_ascii_whitespace();
        let id = fields.next().unwrap();
        let mut files = Vec::new();
        for name in fields {
            collect(Path::new(name), &mut files)?;
        }
        files.sort();
        ensure!(!files.is_empty(), "empty {id}");
        jobs.extend(files.into_iter().map(|file| (id.to_owned(), file)));
    }
    println!("id\tpath\tbytes\tsha256");
    for chunk in jobs.chunks(2048) {
        let records: Result<Vec<_>> = chunk
            .par_iter()
            .map(|(id, path)| {
                let mut file = fs::File::open(path)?;
                let info = file.metadata()?;
                let mut hash = Sha256::new();
                let size = io::copy(&mut file, &mut hash)?;
                ensure!(
                    info.len() == size && info.modified()? == file.metadata()?.modified()?,
                    "changed {path}"
                );
                Ok(format!("{id}\t{path}\t{size}\t{:x}", hash.finalize()))
            })
            .collect();
        println!("{}", records?.join("\n"));
    }
    Ok(())
}
