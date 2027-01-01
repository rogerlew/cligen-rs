use anyhow::{Result, bail, ensure};
use hourly_forcing::Release;
use std::{
    io::{self, Write},
    path::Path,
};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    ensure!(
        args.len() >= 3,
        "usage: hourly-forcing RELEASE_DIR CATALOG_SHA256 daily | hours FIRST_UTC END_UTC NETWORK/STATION ..."
    );
    let root = Path::new(&args[0]);
    let digest = &args[1];
    let c = Release::open(root, digest)?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    match args[2].as_str() {
        "daily" if args.len() == 3 => {
            let rows = c.daily()?;
            serde_json::to_writer(&mut out, &rows)?;
        }
        "hours" if args.len() >= 6 => {
            c.steps(&args[5..], args[3].parse()?..args[4].parse()?, |_, step| {
                for row in step {
                    serde_json::to_writer(&mut out, row)?;
                    writeln!(out)?
                }
                Ok(())
            })?;
        }
        _ => bail!("expected daily or hours FIRST_UTC END_UTC NETWORK/STATION ..."),
    }
    Ok(out.flush()?)
}
