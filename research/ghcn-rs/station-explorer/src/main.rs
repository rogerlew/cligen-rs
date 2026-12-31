//! Q0 offline builder. DuckDB scans the archives, Rust binds the snapshot,
//! validates the field registry, fingerprints inputs and publishes the bundle.
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
};

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!(
            "../../../../docs/work-packages/20261231-station-explorer-refresh/artifacts/",
            $name
        ))
    };
}

const FIELDS: &str = include_str!("../fields.json");
const ASSETS: [&str; 6] = [
    "catalog.json",
    "fields.json",
    "monthly.parquet",
    "observed_monthly.parquet",
    "support.parquet",
    "annual.parquet",
];

fn validate_fields(fields: &Value) -> Result<()> {
    let entries = fields["monthly"]
        .as_object()
        .context("monthly dictionary")?;
    let channels = fields["channels"]
        .as_array()
        .context("channel dictionary")?;
    ensure!(channels.len() == 6);
    for (i, channel) in channels.iter().enumerate() {
        ensure!(channel["bit"] == 1 << i, "unexpected channel bit");
    }
    for (id, info) in entries {
        let cols = info.as_array().context("field definition")?;
        ensure!(
            matches!(cols.len(), 2 | 4)
                && cols[..2]
                    .iter()
                    .all(|x| x.as_str().is_some_and(|s| !s.is_empty())),
            "invalid description for {id}"
        );
        if cols.len() == 4 {
            ensure!(
                channels.iter().any(|c| c["bit"] == cols[2]),
                "unknown bit for {id}"
            );
            let count = cols[3].as_str().context("missing sample field")?;
            ensure!(
                entries
                    .get(count)
                    .and_then(Value::as_array)
                    .is_some_and(|v| v.len() == 2),
                "unknown denominator for {id}"
            );
        }
    }
    Ok(())
}

fn digest(path: &Path) -> Result<String> {
    let mut sha = Sha256::new();
    let mut input = io::BufReader::with_capacity(1024 * 1024, fs::File::open(path)?);
    io::copy(&mut input, &mut sha)?;
    Ok(format!("{:x}", sha.finalize()))
}

fn attach(alias: &str, path: &Path) -> Result<String> {
    let name = path.to_str().context("expected UTF-8 input path")?;
    ensure!(!name.contains(['\n', '\r']), "invalid archive path");
    Ok(format!(
        "ATTACH '{}' AS {alias} (READ_ONLY);",
        name.replace('\'', "''")
    ))
}

fn extract(dir: &Path, g: &Path, s: &Path) -> Result<()> {
    fs::write(dir.join("fields.json"), FIELDS)?;
    fs::write(dir.join("schema.csv"), fixture!("schema.csv"))?;
    fs::write(dir.join("axis.csv"), fixture!("axis.csv"))?;
    let sql = [
        &attach("g", g)?,
        &attach("s", s)?,
        include_str!("../guard.sql"),
        include_str!("../views.sql"),
        include_str!("../check.sql"),
        include_str!("../source.sql"),
        include_str!("../hourly.sql"),
        include_str!("../export.sql"),
    ]
    .join("\n");
    let mut child = Command::new("duckdb")
        .args(["-batch", "-bail", "-init", "/dev/null", "-list", ":memory:"])
        .current_dir(dir)
        .stdin(Stdio::piped())
        .spawn()
        .context("start DuckDB 2.0.1 CLI")?;
    let sent = child
        .stdin
        .take()
        .context("DuckDB stdin")?
        .write_all(sql.as_bytes());
    ensure!(
        child.wait()?.success(),
        "DuckDB archive checks or extraction failed"
    );
    sent?;
    ensure!(
        fs::read_to_string(dir.join("sources.csv"))? == fixture!("sources.csv"),
        "source inventory or station metadata changed"
    );
    Ok(())
}

fn build(dir: &Path, g: &Path, s: &Path) -> Result<()> {
    validate_fields(&serde_json::from_str(FIELDS)?)?;
    let before = [fs::metadata(g)?.modified()?, fs::metadata(s)?.modified()?];
    extract(dir, g, s)?;
    let mut inventory: Vec<Value> =
        serde_json::from_reader(fs::File::open(dir.join("inventory.json"))?)?;
    ensure!(
        inventory.len() == 2
            && inventory[0]["network"] == "GHCN"
            && inventory[1]["network"] == "SNOTEL"
    );
    let hashes = thread::scope(|scope| -> Result<_> {
        let first = scope.spawn(|| digest(g));
        let second = digest(s)?;
        Ok([
            first
                .join()
                .map_err(|_| anyhow::anyhow!("digest thread"))??,
            second,
        ])
    })?;
    for (i, path) in [g, s].into_iter().enumerate() {
        ensure!(
            fs::metadata(path)?.modified()? == before[i],
            "archive changed while building"
        );
        inventory[i]["file_sha256"] = json!(hashes[i]);
    }
    let mut assets = serde_json::Map::new();
    for name in ASSETS {
        let path = dir.join(name);
        assets.insert(
            name.into(),
            json!({"bytes":path.metadata()?.len(),"sha256":digest(&path)?}),
        );
    }
    let manifest = json!({
        "format":"station-explorer-q0-v1","release":"ghcn-v4-snotel-v3",
        "scope":"retrospective research only","builder_version":env!("CARGO_PKG_VERSION"),
        "builder_sha256":digest(&env::current_exe()?)?,
        "duckdb":"v2.0.1","calendar":"fixed-offset-start-v1","grade_policy":null,
        "sources":inventory,"assets":assets
    });
    for name in ["inventory.json", "sources.csv", "axis.csv", "schema.csv"] {
        fs::remove_file(dir.join(name))?;
    }
    fs::write(
        dir.join("manifest.json"),
        serde_json::to_string_pretty(&manifest)? + "\n",
    )?;
    Ok(())
}

fn publish(dest: &Path, produce: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    ensure!(!dest.try_exists()?, "destination already exists");
    let parent = dest.parent().context("output parent")?;
    fs::create_dir_all(parent)?;
    let stage = parent.join(format!(".explorer-staging-{}", std::process::id()));
    fs::create_dir(&stage)?;
    let result = produce(&stage).and_then(|()| {
        ensure!(!dest.try_exists()?, "destination appeared during build");
        fs::rename(&stage, dest)?;
        Ok(())
    });
    if result.is_err() {
        fs::remove_dir_all(&stage).context("remove incomplete stage")?;
    }
    result
}

fn main() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [ghcn, snotel, dest] = args.as_slice() else {
        bail!("usage: station-explorer GHCN.duckdb SNOTEL.duckdb NEW_DIRECTORY")
    };
    let g = ghcn.canonicalize().context("GHCN archive")?;
    let s = snotel.canonicalize().context("SNOTEL archive")?;
    ensure!(
        g != s && g.is_file() && s.is_file(),
        "two distinct archives required"
    );
    publish(dest, |dir| build(dir, &g, &s))?;
    println!("Verified {}", dest.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dictionary_requires_known_denominators_and_bits() {
        let mut data: Value = serde_json::from_str(FIELDS).unwrap();
        validate_fields(&data).unwrap();
        data["monthly"]["wet_skew"][3] = json!("missing");
        assert!(validate_fields(&data).is_err());
        data["monthly"]["wet_skew"][3] = json!("wet_days");
        data["monthly"]["wet_skew"][2] = json!(128);
        assert!(validate_fields(&data).is_err());
    }

    #[test]
    fn input_paths_are_quoted() {
        assert_eq!(
            attach("g", Path::new("Joe's.db")).unwrap(),
            "ATTACH 'Joe''s.db' AS g (READ_ONLY);"
        );
        assert!(attach("s", Path::new("a\n.exit")).is_err());
    }

    #[test]
    fn failed_build_preserves_publication() -> Result<()> {
        let root = env::temp_dir().join(format!("explorer-test-{}", std::process::id()));
        fs::create_dir(&root)?;
        let dest = root.join("bundle");
        assert!(
            publish(&dest, |dir| {
                fs::write(dir.join("partial"), "x")?;
                bail!("interrupted")
            })
            .is_err()
        );
        assert_eq!(root.read_dir()?.count(), 0);
        publish(&dest, |dir| Ok(fs::write(dir.join("existing"), "good")?))?;
        assert!(publish(&dest, |_| panic!("must not replace existing output")).is_err());
        assert_eq!(fs::read_to_string(dest.join("existing"))?, "good");
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
