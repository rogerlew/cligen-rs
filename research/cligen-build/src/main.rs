mod cleanup;
mod engine;
mod fixture;
mod graph;
mod national;
mod pair;
mod store;
mod telemetry;

use anyhow::{Context, Result, ensure};
use clap::{Parser, ValueEnum};
use serde_json::{Value, json};
use std::{
    path::{Component, Path, PathBuf},
    process::ExitCode,
    time::Instant,
};

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum Action {
    Plan,
    Build,
    Verify,
    Clean,
}

#[derive(Parser)]
#[command(
    version,
    about = "Offline climate build engine (fixture, GHCN and SNOTEL adapters)"
)]
struct Args {
    #[arg(value_enum)]
    command: Action,
    #[arg(long)]
    snapshot: PathBuf,
    #[arg(long)]
    ghcn_kit: Option<PathBuf>,
    #[arg(long)]
    snotel_kit: Option<PathBuf>,
    #[arg(long)]
    store: PathBuf,
    #[arg(long, conflicts_with = "network", required_unless_present = "network")]
    all: bool,
    #[arg(long,value_parser=["ghcn","snotel"])]
    network: Option<String>,
    #[arg(long)]
    json: bool,
    #[arg(long)]
    full: bool,
    #[arg(long)]
    baseline: Option<PathBuf>,
    #[arg(long)]
    intermediates: bool,
    #[arg(long, requires = "intermediates")]
    apply: Option<String>,
    #[arg(
        long,
        requires = "network",
        requires = "ghcn_kit",
        requires = "snotel_kit"
    )]
    restore: Option<String>,
    #[arg(long)]
    threads: Option<usize>,
    #[arg(long, requires = "ghcn_kit", requires = "snotel_kit")]
    rayon_workers: Option<u8>,
    #[arg(long,default_value_t=1024*graph::MIB)]
    memory_bytes: u64,
    #[arg(long,default_value_t=256*graph::MIB)]
    scratch_bytes: u64,
    #[arg(long,default_value_t=10*1024*graph::MIB)]
    reserve_bytes: u64,
}
impl Args {
    fn networks(&self) -> Vec<String> {
        if self.all {
            graph::NETWORKS.map(String::from).to_vec()
        } else {
            vec![self.network.clone().unwrap()]
        }
    }
    fn validate(&mut self) -> Result<()> {
        ensure!(
            self.full == self.baseline.is_some() && (!self.full || self.command == Action::Verify),
            "--full and --baseline FILE must be used together with verify"
        );
        ensure!(
            self.intermediates == (self.command == Action::Clean),
            "only clean --intermediates is supported"
        );
        ensure!(self.threads != Some(0), "--threads must be positive");
        ensure!(
            self.apply.as_deref().is_none_or(graph::valid_hash),
            "invalid cleanup plan ID"
        );
        ensure!(
            self.restore.is_none() || self.command == Action::Build,
            "restore requires build"
        );
        ensure!(!self.snapshot.is_symlink(), "linked manifest");
        self.snapshot = self.snapshot.canonicalize().context("locate snapshot")?;
        let input = self.snapshot.parent().context("snapshot needs a parent")?;
        ensure!(!self.store.as_os_str().is_empty(), "empty store path");
        let mut root = std::env::current_dir()?;
        for part in self.store.components() {
            ensure!(part != Component::ParentDir, "use a store path without ..");
            root.push(part);
            if root.try_exists()? {
                root = root.canonicalize()?;
            } else {
                ensure!(!root.is_symlink(), "dangling store link");
            }
        }
        ensure!(
            !root.starts_with(input) && !input.starts_with(&root) && !self.store.is_symlink(),
            "snapshot and store must be separate"
        );
        ensure!(
            !root.try_exists()? || root.is_dir(),
            "store must be a directory"
        );
        store::check_root(&root)?;
        if let (Some(g), Some(s)) = (&self.ghcn_kit, &self.snotel_kit) {
            let (g, s) = (g.canonicalize()?, s.canonicalize()?);
            ensure!(
                !g.starts_with(&s) && !s.starts_with(&g),
                "use distinct GHCN and SNOTEL kits"
            );
        }
        for kit in [&self.ghcn_kit, &self.snotel_kit].into_iter().flatten() {
            let kit = kit.canonicalize()?;
            ensure!(
                !root.starts_with(&kit)
                    && !kit.starts_with(&root)
                    && !input.starts_with(&kit)
                    && !kit.starts_with(input),
                "keep the kit, store and snapshot separate"
            );
        }
        self.store = root;
        Ok(())
    }
}
fn available(root: &Path) -> Result<u64> {
    let existing = root
        .ancestors()
        .find(|p| p.is_dir())
        .context("store volume")?;
    Ok(fs2::available_space(existing)?)
}
fn error(report: &mut Value, code: u8, id: &str, message: String) {
    let (category, recovery) = match code {
        2 => ("invalid", "correct arguments, paths or snapshot manifest"),
        3 => ("input", "restore the declared source by digest"),
        4 => (
            "resource",
            "check the writer lock, resource limits and available space",
        ),
        6 => (
            "verification",
            "inspect the release and baseline, then rebuild if needed",
        ),
        _ => ("stage", "inspect the failed run and repeat the build"),
    };
    report["errors"]
        .as_array_mut()
        .unwrap()
        .push(json!({"category":category,"id":id,"message":message,"recovery":recovery}));
}
fn main() -> ExitCode {
    let started = Instant::now();
    let mut result = json!({"schema_version":1,"command":null,"snapshot_id":null,"networks":[],
 "status":"failed","stages":[],"resources":{},"releases":{},"errors":[]});
    let mut code = 2;
    let mut machine = std::env::args_os().any(|v| v == "--json");
    match Args::try_parse() {
        Err(e) if e.exit_code() == 0 => {
            let _ = e.print();
            return ExitCode::SUCCESS;
        }
        Err(e) => error(&mut result, 2, "cli", e.to_string()),
        Ok(mut args) => {
            machine = args.json;
            result["command"] = json!(args.command);
            result["networks"] = json!(args.networks());
            let outcome = args.validate().and_then(|_| {
                if args.ghcn_kit.is_some() && args.snotel_kit.is_some() {
                    pair::run(&args, &mut result, &mut code)
                } else if args.ghcn_kit.is_some() || args.snotel_kit.is_some() {
                    national::run(&args, &mut result, &mut code)
                } else {
                    engine::run(&args, &mut result, &mut code)
                }
            });
            match outcome {
                Ok(()) => {
                    code = 0;
                    result["status"] = json!("ok");
                }
                Err(e) if result["errors"].as_array().unwrap().is_empty() => {
                    error(&mut result, code, "command", format!("{e:#}"))
                }
                Err(_) => {}
            }
        }
    }
    result["elapsed_ms"] = json!(started.elapsed().as_millis());
    result["resources"]["hashed_bytes"] =
        json!(store::HASH_BYTES.load(std::sync::atomic::Ordering::Relaxed));
    if machine {
        println!("{result}");
    } else {
        println!("{}", serde_json::to_string_pretty(&result).unwrap());
    }
    ExitCode::from(code)
}
