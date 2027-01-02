use super::*;
use sha2::{Digest, Sha256};
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
}
impl Entry {
    pub fn measure(root: &Path, name: &str) -> Result<Self> {
        let p = root.join(name);
        ensure!(
            p.is_file() && p.canonicalize()? == p,
            "missing or linked file {name}"
        );
        let mut h = Sha256::new();
        let bytes = std::io::copy(&mut fs::File::open(&p)?, &mut h)?;
        Ok(Self {
            path: name.into(),
            bytes,
            sha256: format!("{:x}", h.finalize()),
        })
    }
    pub fn check(&self, root: &Path) -> Result<()> {
        ensure!(
            &Self::measure(root, &self.path)? == self,
            "digest mismatch {}",
            self.path
        );
        Ok(())
    }
}
