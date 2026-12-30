//! The synthetic adapter exercises actual Parquet and standalone DuckDB artifacts.
//! SQL paths below are generated from keys and private run IDs, never manifest paths.
use crate::graph::*;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, env, fs, path::Path, process::Command};

pub type Data = BTreeMap<String, Vec<Option<i32>>>;
pub fn input(root: &Path, f: &Source) -> Result<Vec<Option<i32>>> {
    let path = root.join(&f.path);
    ensure!(
        path.canonicalize()?.starts_with(root) && path.is_file(),
        "input escapes source root or is not a file"
    );
    ensure!(path.metadata()?.len() == f.bytes, "length mismatch");
    let bytes = fs::read(path)?;
    ensure!(sha(&bytes) == f.sha256, "digest mismatch");
    let values: Vec<Option<i32>> = serde_json::from_slice(&bytes)?;
    ensure!(
        values.len() == HOURS,
        "expected {HOURS} UTC interval starts"
    );
    Ok(values)
}

fn command() -> Result<Command> {
    let binary = if let Some(path) = env::var_os("CLIGEN_BUILD_DUCKDB") {
        std::path::PathBuf::from(path).canonicalize()?
    } else {
        let paths = env::var_os("PATH").context("PATH missing")?;
        env::split_paths(&paths)
            .map(|p| p.join("duckdb"))
            .find(|p| p.is_file())
            .context("set CLIGEN_BUILD_DUCKDB or put DuckDB on PATH")?
            .canonicalize()?
    };
    Ok(Command::new(binary))
}
pub fn tool() -> Result<String> {
    let out = command()?
        .args(["-no-agent", "-version"])
        .output()
        .context("set CLIGEN_BUILD_DUCKDB or put DuckDB on PATH")?;
    let version = String::from_utf8(out.stdout)?;
    ensure!(
        out.status.success() && version.trim() == "v2.0.1 (Cyanoptera) 8d78114e90",
        "expected DuckDB 2.0.1 8d78114e90"
    );
    Ok(version.trim().into())
}
fn sql(root: &Path, db: &str, readonly: bool, statement: &str) -> Result<Vec<u8>> {
    let mut cmd = command()?;
    cmd.current_dir(root)
        .args(["-no-agent", "-init", "/dev/null", "-bail", "-json"]);
    if readonly {
        cmd.arg("-readonly");
    }
    let sql = format!(
        "SET threads=1; SET memory_limit='64MiB'; SET max_temp_directory_size='0B';
 SET autoinstall_known_extensions=false; SET autoload_known_extensions=false; {statement}"
    );
    let out = cmd.arg(db).arg(sql).output().context("execute DuckDB")?;
    ensure!(
        out.status.success(),
        "DuckDB: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(out.stdout)
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Stats {
    pub rows: usize,
    pub keys: usize,
    pub first_utc_hour: i64,
    pub last_utc_hour: i64,
    pub observed: usize,
    pub missing: usize,
    pub filled: usize,
    pub logical_sha256: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    series: String,
    utc_hour: i64,
    value: Option<i32>,
    origin: Option<String>,
}

pub fn write(root: &Path, g: &Graph, n: &Node, data: &Data, path: &str) -> Result<Stats> {
    let parents = || {
        n.parents
            .iter()
            .map(|i| format!("read_parquet('objects/{}/part.parquet')", g.nodes[*i].key))
    };
    let query = match n.stage {
        Stage::Normalize => {
            let values = data[&n.part]
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    format!(
                        "({},{}::INTEGER)",
                        FIRST + i as i64,
                        v.map_or("NULL".into(), |x| x.to_string())
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "SELECT '{}' AS series, t::BIGINT AS utc_hour, v AS value, if(v IS NULL,NULL,'{}') AS origin FROM (VALUES {values}) a(t,v)",
                n.part, n.part
            )
        }
        Stage::Fill => {
            let union = parents()
                .enumerate()
                .map(|(i, p)| format!("SELECT *, {i} AS priority FROM {p}"))
                .collect::<Vec<_>>()
                .join(" UNION ALL ");
            format!(
                "SELECT '{}' AS series,utc_hour,arg_min(value,priority) AS value,arg_min(origin,priority) AS origin FROM ({union}) GROUP BY utc_hour",
                n.part
            )
        }
        Stage::Assemble => parents()
            .map(|p| format!("FROM {p}"))
            .collect::<Vec<_>>()
            .join(" UNION ALL "),
    };
    let ordered = format!("SELECT * FROM ({query}) ORDER BY series,utc_hour");
    if n.stage == Stage::Assemble {
        sql(
            root,
            path,
            false,
            &format!("CREATE TABLE hourly AS {ordered}; CHECKPOINT;"),
        )?;
        ensure!(
            !root.join(format!("{path}.wal")).exists(),
            "uncheckpointed WAL"
        );
    } else {
        sql(
            root,
            ":memory:",
            false,
            &format!("COPY ({ordered}) TO '{path}' (FORMAT PARQUET,COMPRESSION ZSTD);"),
        )?;
    }
    inspect(root, g, n, path)
}

pub fn inspect(root: &Path, g: &Graph, n: &Node, path: &str) -> Result<Stats> {
    let (bytes, mut expected) = if n.stage == Stage::Assemble {
        let query = "SELECT if(
   (SELECT count(*)=1 AND min(table_name)='hourly' AND min(table_type)='BASE TABLE' AND min(table_schema)='main' FROM information_schema.tables)
   AND (SELECT list(column_name||':'||data_type ORDER BY ordinal_position)
    = ['series:VARCHAR','utc_hour:BIGINT','value:INTEGER','origin:VARCHAR'] FROM information_schema.columns),
    'ok',error('unexpected release schema')) AS valid";
        let check = sql(root, path, true, query)?;
        ensure!(!check.is_empty(), "missing schema");
        let bytes = sql(
            root,
            path,
            true,
            "SELECT * FROM hourly ORDER BY series,utc_hour;",
        )?;
        (
            bytes,
            n.parents
                .iter()
                .map(|i| g.nodes[*i].part.as_str())
                .collect::<Vec<_>>(),
        )
    } else {
        (
            sql(
                root,
                ":memory:",
                false,
                &format!("SELECT * FROM read_parquet('{path}') ORDER BY series,utc_hour;"),
            )?,
            vec![n.part.as_str()],
        )
    };
    expected.sort_unstable();
    let rows: Vec<Row> = serde_json::from_slice(&bytes)?;
    ensure!(rows.len() == expected.len() * HOURS, "row count");
    for (i, r) in rows.iter().enumerate() {
        ensure!(
            r.series == expected[i / HOURS] && r.utc_hour == FIRST + (i % HOURS) as i64,
            "key or calendar mismatch"
        );
        ensure!(
            r.value.is_some() == r.origin.is_some()
                && (n.stage == Stage::Normalize || r.value.is_some()),
            "unfilled hour or missing origin"
        );
    }
    let observed = rows
        .iter()
        .filter(|r| r.origin.as_deref() == Some(&r.series))
        .count();
    let missing = rows.iter().filter(|r| r.value.is_none()).count();
    Ok(Stats {
        rows: rows.len(),
        keys: rows.len(),
        first_utc_hour: FIRST,
        last_utc_hour: FIRST + HOURS as i64 - 1,
        observed,
        missing,
        filled: rows.len() - observed - missing,
        logical_sha256: sha(serde_json::to_vec(&rows)?),
    })
}
