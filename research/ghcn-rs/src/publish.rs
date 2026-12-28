//! Publish a small catalog over the station arrays, with physical outage and answer tables.
use super::*;
use std::process::{Command, Stdio};

pub fn publish(dir: &Path, screen: &Path, mask: &Path) -> Result<()> {
    let names = ["panels", "masked", "development", "reserved"];
    for name in names {
        for ext in ["building", "duckdb", "building.wal", "duckdb.wal"] {
            ensure!(
                !dir.join(format!("{name}.{ext}")).exists(),
                "inspect previous {name}.{ext} before publishing"
            );
        }
    }
    let path = |p: &Path| -> Result<String> {
        let s = p
            .canonicalize()?
            .to_str()
            .context("non UTF-8 path")?
            .to_owned();
        ensure!(
            !s.contains(['*', '?', '[', ']', '@', '\n']),
            "invalid glob root"
        );
        Ok(s.replace(char::from(92), "/").replace('\'', "''"))
    };
    let sql = format!("SET threads={};\n", std::thread::available_parallelism()?)
        + &include_str!("../sql/build.sql")
            .replace("@SCREEN@", &path(screen)?)
            .replace("@MASK@", &path(mask)?);
    let mut child = Command::new("duckdb")
        .args(["-no-agent", "-batch", "-bail", "-list", ":memory:"])
        .current_dir(dir)
        .stdin(Stdio::piped())
        .spawn()
        .context("DuckDB CLI v2.0.1 required on PATH")?;
    let write = child.stdin.take().unwrap().write_all(sql.as_bytes());
    ensure!(child.wait()?.success(), "DuckDB import failed");
    write?;
    for name in names {
        ensure!(
            dir.join(format!("{name}.building")).is_file(),
            "missing output"
        );
    }
    for name in names {
        fs::rename(
            dir.join(format!("{name}.building")),
            dir.join(format!("{name}.duckdb")),
        )?;
    }
    Ok(())
}
