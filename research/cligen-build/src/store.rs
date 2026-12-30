//! Single writer, immutable verified objects and an atomic release mapping.
//! All staging and quarantines share the destination filesystem.
use crate::{
    fixture::{self, Stats},
    graph::*,
};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Serialize, Deserialize, PartialEq, Eq, Clone)]
#[serde(deny_unknown_fields)]
pub struct Published {
    pub release_id: String,
    pub terminal: String,
    pub lineage: BTreeMap<String, String>,
}
pub type Mapping = BTreeMap<String, Published>;

pub fn publication(g: &Graph, i: usize) -> Published {
    let n = &g.nodes[i];
    let lineage = g.lineage(i);
    let release_id = digest(
        &json!({"network":n.part,"projection":digest(&json!(lineage)),"terminal":n.key,"schema":CONTRACT}),
    );
    Published {
        release_id,
        terminal: n.key.clone(),
        lineage,
    }
}
pub fn object(n: &Node) -> String {
    format!("objects/{}", n.key)
}
pub fn release(p: &Published) -> String {
    format!("releases/{}", p.release_id)
}
pub fn data(dir: &str, n: &Node) -> String {
    format!("{dir}/{}", n.stage.file())
}
pub fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    ensure!(
        path.is_file() && !path.is_symlink(),
        "invalid file {}",
        path.display()
    );
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
pub fn current(root: &Path) -> Result<Mapping> {
    let file = root.join("current.json");
    if !file.try_exists()? {
        return Ok(Mapping::new());
    }
    let map: Mapping = read_json(&file)?;
    for (net, p) in &map {
        ensure!(
            NETWORKS.contains(&net.as_str())
                && valid_hash(&p.release_id)
                && valid_hash(&p.terminal),
            "invalid current mapping"
        );
    }
    Ok(map)
}
// Do not follow store-managed links, including dangling symlinks.
pub fn check_root(root: &Path) -> Result<()> {
    for name in ["objects", "releases", "runs", "current.json", "writer.lock"] {
        ensure!(!root.join(name).is_symlink(), "unsafe store path {name}");
    }
    Ok(())
}
pub fn lock(root: &Path) -> Result<File> {
    fs::create_dir_all(root)?;
    check_root(root)?;
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(root.join("writer.lock"))?;
    fs2::FileExt::try_lock_exclusive(&file).context("store already has a writer")?;
    Ok(file)
}
pub fn sync_dir(path: &Path) -> Result<()> {
    File::open(path)?.sync_all()?;
    Ok(())
}
pub fn write_new(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut file = File::create_new(path)?;
    file.write_all(&serde_json::to_vec_pretty(value)?)?;
    file.sync_all()?;
    Ok(())
}
// The CLI handles one command per process. The inventory, candidate
// and release may be three names/lookups of the same immutable file.
// Keep the descriptor open to prevent inode recycling until command exit.
#[derive(Ord, PartialOrd, Eq, PartialEq)]
struct FileId(u64, u64, u64, i64, i64, i64, i64);
impl FileId {
    fn read(file: &File) -> Result<Self> {
        use std::os::unix::fs::MetadataExt;
        let m = file.metadata()?;
        Ok(Self(
            m.dev(),
            m.ino(),
            m.len(),
            m.mtime(),
            m.mtime_nsec(),
            m.ctime(),
            m.ctime_nsec(),
        ))
    }
}
static IMMUTABLE: std::sync::Mutex<BTreeMap<FileId, (File, String)>> =
    std::sync::Mutex::new(BTreeMap::new());
pub fn hash_file(path: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    use std::os::unix::fs::MetadataExt;
    ensure!(
        path.is_file() && !path.is_symlink(),
        "missing or linked output"
    );
    let mut file = File::open(path)?;
    let meta = file.metadata()?;
    let shared = meta.nlink() >= 2
        && meta.permissions().readonly()
        && path.extension().is_some_and(|s| s == "duckdb");
    let id = FileId::read(&file)?;
    if shared && let Some((_, hash)) = IMMUTABLE.lock().unwrap().get(&id) {
        return Ok(hash.clone());
    }
    let mut hash = Sha256::new();
    let bytes = io::copy(&mut file, &mut hash)?;
    HASH_BYTES.fetch_add(bytes, std::sync::atomic::Ordering::Relaxed);
    let hash = format!("{:x}", hash.finalize());
    ensure!(
        id == FileId::read(&file)?,
        "file changed during verification"
    );
    if shared {
        IMMUTABLE.lock().unwrap().insert(id, (file, hash.clone()));
    }
    Ok(hash)
}
pub static HASH_BYTES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub version: u32,
    pub key: String,
    pub material: Value,
    pub schema: String,
    pub output: String,
    pub bytes: u64,
    pub sha256: String,
    pub stats: Stats,
    pub validated: bool,
}
pub fn check(root: &Path, dir: &str, n: &Node) -> Result<Receipt> {
    let folder = root.join(dir);
    ensure!(
        folder.is_dir() && !folder.is_symlink(),
        "missing or linked directory"
    );
    let receipt = folder.join("receipt.json");
    let r: Receipt = read_json(&receipt).context("missing or invalid receipt")?;
    let checksum = folder.join("receipt.sha256");
    ensure!(
        !checksum.is_symlink()
            && checksum.is_file()
            && checksum.metadata()?.len() == 64
            && hash_file(&receipt)? == fs::read_to_string(checksum)?,
        "receipt checksum mismatch"
    );
    ensure!(
        r.version == 1
            && r.validated
            && r.key == n.key
            && r.material == n.material
            && r.schema == CONTRACT
            && r.output == n.stage.file(),
        "receipt identity mismatch"
    );
    let path = folder.join(&r.output);
    ensure!(
        path.metadata()?.len() == r.bytes && hash_file(&path)? == r.sha256,
        "output digest mismatch"
    );
    ensure!(
        !folder.join(format!("{}.wal", r.output)).try_exists()?,
        "unexpected WAL"
    );
    Ok(r)
}

pub struct Run<'a> {
    pub root: &'a Path,
    pub id: String,
}
impl<'a> Run<'a> {
    pub fn new(root: &'a Path) -> Result<Self> {
        let id = format!(
            "runs/{}-{}",
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)?
                .as_nanos(),
            std::process::id()
        );
        for d in ["objects", "releases", "runs"] {
            fs::create_dir_all(root.join(d))?;
        }
        fs::create_dir(root.join(&id))?;
        sync_dir(root)?;
        Ok(Self { root, id })
    }
    pub fn dir(&self) -> PathBuf {
        self.root.join(&self.id)
    }
    fn commit(&self, temp: &str, dest: &str, n: &Node, stats: Stats) -> Result<()> {
        let dir = self.root.join(temp);
        let path = dir.join(n.stage.file());
        File::open(&path)?.sync_all()?;
        let receipt = Receipt {
            version: 1,
            key: n.key.clone(),
            material: n.material.clone(),
            schema: CONTRACT.into(),
            output: n.stage.file().into(),
            bytes: path.metadata()?.len(),
            sha256: hash_file(&path)?,
            stats,
            validated: true,
        };
        ensure!(
            receipt.bytes < n.stage.budget(),
            "output exceeds stage reservation"
        );
        let file = dir.join("receipt.json");
        write_new(&file, &receipt)?;
        let mut checksum = File::create_new(dir.join("receipt.sha256"))?;
        checksum.write_all(hash_file(&file)?.as_bytes())?;
        checksum.sync_all()?;
        sync_dir(&dir)?;
        check(self.root, temp, n)?;
        let target = self.root.join(dest);
        ensure!(!target.is_symlink(), "linked destination");
        fault("before", &n.id)?;
        if target.try_exists()? {
            // Valid objects are never replaced. Keep all damaged material for diagnosis.
            ensure!(
                check(self.root, dest, n).is_err(),
                "destination unexpectedly valid"
            );
            fs::rename(
                &target,
                self.dir().join(format!("bad-{}", dest.replace('/', "-"))),
            )?;
        }
        fs::rename(&dir, &target)?;
        sync_dir(target.parent().unwrap())?;
        sync_dir(&self.dir())?;
        fault("after", &n.id)
    }
    pub fn execute(&self, g: &Graph, n: &Node, inputs: &fixture::Data) -> Result<()> {
        let tmp = format!("{}/{}", self.id, n.key);
        fs::create_dir(self.root.join(&tmp))?;
        let stats = fixture::write(self.root, g, n, inputs, &data(&tmp, n))?;
        self.commit(&tmp, &object(n), n, stats)
    }
    pub fn stage_release(&self, g: &Graph, n: &Node, p: &Published) -> Result<()> {
        let dest = release(p);
        if check(self.root, &dest, n).is_ok() {
            return Ok(());
        }
        let original = check(self.root, &object(n), n)?;
        let tmp = format!("{}/publish-{}", self.id, n.part);
        fs::create_dir(self.root.join(&tmp))?;
        let path = data(&tmp, n);
        fs::copy(self.root.join(data(&object(n), n)), self.root.join(&path))?;
        ensure!(
            hash_file(&self.root.join(&path))? == original.sha256,
            "publication copy differs"
        );
        let stats = fixture::inspect(self.root, g, n, &path)?;
        ensure!(
            stats == original.stats,
            "release logical signature mismatch"
        );
        self.commit(&tmp, &dest, n, stats)
    }
    pub fn publish(&self, old: &Mapping, new: &Mapping) -> Result<()> {
        if old == new {
            return Ok(());
        }
        write_new(&self.dir().join("previous.json"), old)?;
        let tmp = self.dir().join("next.json");
        write_new(&tmp, new)?;
        sync_dir(&self.dir())?;
        fault("publish", "current")?;
        fs::rename(tmp, self.root.join("current.json"))?;
        // The mapping is visible now. A sync error affects crash durability,
        // but reporting a failed transaction would misstate the reader-visible result.
        if let Err(e) = sync_dir(self.root) {
            eprintln!("published, directory sync failed: {e}");
        }
        Ok(())
    }
}
fn fault(when: &str, id: &str) -> Result<()> {
    if cfg!(debug_assertions)
        && std::env::var("CLIGEN_BUILD_TEST_FAULT").ok() == Some(format!("{when}:{id}"))
    {
        bail!("injected failure {when}:{id}");
    }
    Ok(())
}

#[cfg(test)]
mod immutable_tests {
    use super::*;
    #[test]
    fn replacement_at_a_release_path_is_rehashed() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("immutable-hashes-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let release = dir.join("climate.duckdb");
        for contents in ["first", "other"] {
            let candidate = dir.join(format!("{contents}.duckdb"));
            fs::write(&candidate, contents)?;
            let mut mode = candidate.metadata()?.permissions();
            mode.set_readonly(true);
            fs::set_permissions(&candidate, mode)?;
            fs::hard_link(&candidate, &release)?;
            assert_eq!(hash_file(&candidate)?, sha(contents));
            assert_eq!(hash_file(&release)?, sha(contents));
            fs::remove_file(&release)?;
        }
        fs::remove_dir_all(dir)?;
        Ok(())
    }
}
