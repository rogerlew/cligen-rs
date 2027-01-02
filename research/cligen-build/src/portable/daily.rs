//! B0 monthly rows are the lossless source. The simplified daily view drops flags.
use super::*;
use std::fmt::Write as _;
use std::process::{Command, Stdio};

pub fn duck(root: &Path, body: &str) -> Result<Value> {
    let tool = match std::env::var_os("CLIGEN_BUILD_DUCKDB") {
        Some(p) => PathBuf::from(p).canonicalize()?,
        None => std::env::split_paths(&std::env::var_os("PATH").context("missing PATH")?)
            .map(|p| p.join("duckdb"))
            .find(|p| p.is_file())
            .context("supply DuckDB 2.0.1")?
            .canonicalize()?,
    };
    let mut child = Command::new(tool)
        .current_dir(root)
        .args([
            "-no-agent",
            "-init",
            "/dev/null",
            "-json",
            "-bail",
            ":memory:",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let workers = rayon::current_num_threads().min(8);
    let sql = format!(
        "SET threads={workers}; SET memory_limit='8GiB'; SET max_temp_directory_size='0B';
 SET autoinstall_known_extensions=false; SET autoload_known_extensions=false;
 CREATE TEMP TABLE engine AS SELECT if(version()='v2.0.1' AND (SELECT source_id FROM pragma_version())='8d78114e90','ok',error('DuckDB version')) AS ok;
 {body}"
    );
    let write = child.stdin.take().unwrap().write_all(sql.as_bytes());
    let output = child.wait_with_output()?;
    ensure!(output.status.success(), "DuckDB intake failed");
    write?;
    let mut rows: Vec<Value> = serde_json::from_slice(&output.stdout)?;
    ensure!(rows.len() == 1, "expected one result");
    Ok(rows.pop().unwrap())
}

fn compare(sql: &mut String, a: &str, b: &str, label: &str) {
    writeln!(
        sql,
        "CREATE OR REPLACE TEMP TABLE parity AS SELECT if(
 NOT EXISTS (({a}) EXCEPT ALL ({b})) AND NOT EXISTS (({b}) EXCEPT ALL ({a})),
 'pass',error('mismatch {label}')) AS result;"
    )
    .unwrap();
}

pub fn export(root: &Path, db: &Path, sites: &Path) -> Result<Value> {
    let dir = root.join("data/ghcn.daily");
    fs::create_dir_all(&dir)?;
    let quote = |p: &Path| -> Result<String> {
        Ok(p.canonicalize()?
            .to_str()
            .context("non-UTF8")?
            .replace('\'', "''"))
    };
    let mut sql = format!("ATTACH '{}' AS original (READ_ONLY);\n", quote(db)?);
    let mut part = |name: &str, source: &str| {
        let path = format!("data/ghcn.daily/{name}.parquet");
        if !root.join(&path).exists() {
            let threads = rayon::current_num_threads().min(8);
            writeln!(sql,"SET threads=1; COPY ({source}) TO '{path}' (FORMAT PARQUET, COMPRESSION ZSTD, COMPRESSION_LEVEL 3); SET threads={threads};").unwrap();
        }
        compare(&mut sql, source, &format!("FROM '{path}'"), name);
    };
    part("stations", "FROM original.stations");
    part("source", "FROM original.source");
    for i in 0..42 {
        part(
            &format!("monthly-{i:02}"),
            &format!(
                "FROM original.monthly WHERE rowid>={} AND rowid<{}",
                i * 1000000,
                (i + 1) * 1000000
            ),
        );
    }
    writeln!(
        sql,
        "CREATE TEMP TABLE sites AS FROM read_csv('{}');
 CREATE TEMP VIEW packed AS FROM 'data/ghcn.daily/monthly-*.parquet';",
        quote(sites)?
    )
    .unwrap();
    sql.push_str(include_str!("daily.sql"));
    compare(
        &mut sql,
        "FROM before_controls",
        "FROM after_controls",
        "precipitation controls",
    );
    sql.push_str(
        "SELECT if(count(*)=41265925 AND count(line)=count(*) AND min(length(line))=269
 AND max(length(line))=269,'pass',error('daily inventory')) AS parity,
 count(*) AS monthly_rows,countif(element='PRCP') AS prcp_rows,
 min(month_start) AS first_month,max(month_start) AS last_month,
 (SELECT count(*) FROM original.stations) AS stations,
 (SELECT count(*) FROM after_controls) AS controls,
 (SELECT countif(mflag='T') FROM after_controls) AS traces,
 (SELECT countif(month(dt)=2 AND day(dt)=29) FROM after_controls) AS leap_controls,
 (SELECT count(DISTINCT station) FROM sites) AS target_stations
 FROM packed;",
    );
    duck(root, &sql)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leap_month_retains_trace_and_rejects_flagged_readings() {
        let body=format!("
    CREATE SCHEMA original;
    CREATE TABLE sites AS SELECT 'A' station,DATE '2024-02-01' first_day,DATE '2024-02-29' last_day;
    CREATE TABLE original.monthly AS SELECT 'A' station,DATE '2024-02-01' month_start,'PRCP' AS element,
     repeat(' ',21)||'    0T N'||'  100 XN'||'  200  S'||'  300A N'||repeat('-9999   ',24)||'   15  N'||repeat('   10  N',2) AS line;
    CREATE VIEW packed AS FROM original.monthly;
    {}
    SELECT count(*) AS n, max(dt) AS last_date, sum(tenths)::INT AS mm10,
      count(*) FILTER(mflag='T') AS traces FROM after_controls;",include_str!("daily.sql"));
        let counts = duck(Path::new("."), &body).unwrap();
        assert_eq!(
            counts,
            serde_json::json!({"n":2,"last_date":"2024-02-29","mm10":15,"traces":1})
        );
    }
}
