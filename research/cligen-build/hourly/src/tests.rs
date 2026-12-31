use super::*;
fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "qp3-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&d).unwrap();
    d
}
#[test]
fn ownership_and_lock() -> Result<()> {
    let dir = temp("lock");
    let pointer = dir.join("current.json");
    fs::write(&pointer, b"unrelated")?;
    assert!(store::acquire(&dir).is_err());
    assert_eq!(fs::read(&pointer)?, b"unrelated");
    fs::remove_file(&pointer)?;
    let first = store::acquire(&dir)?;
    assert!(store::acquire(&dir).is_err());
    drop(first);
    drop(store::acquire(&dir)?);
    fs::remove_dir_all(&dir)?;
    Ok(())
}
#[test]
#[ignore = "requires the pinned local E2 and B5 fixtures, run by the QP3 replay"]
fn restart_and_repair() -> Result<()> {
    let input = |key| {
        std::env::var_os(key)
            .map(PathBuf::from)
            .context("missing fixture environment")
    };
    let store = input("QP3_FIXTURE")?;
    ensure!(!store.try_exists()?, "fixture must be fresh");
    let mut opts = Args {
        action: Action::Plan,
        b5: input("QP3_B5")?,
        records: input("QP3_RECORDS")?,
        catalog: input("QP3_CATALOG")?,
        store,
        threads: None,
        memory_mib: 2048,
        reserve_mib: 10240,
    };
    paths(&mut opts)?;
    let mut jobs = source::load(&opts)?
        .into_iter()
        .filter(|j| matches!(j.id.as_str(), "GHCN-USW00000209" | "SNOTEL-2170-NV-SNTL"))
        .collect::<Vec<_>>();
    assert_eq!(jobs.len(), 2);
    assert_eq!(execute(&opts, &jobs)?["missing"], 2);
    assert!(!opts.store.exists());
    let pointer = opts.store.join("current.json");
    let previous = opts.store.join("previous.json");
    // Simulate interruption after the first verified object and before station two commits.
    {
        let _guard = store::acquire(&opts.store)?;
        store::build(&opts.store, &jobs[0], opts.reserve_mib)?;
        fs::write(opts.store.join("work/interrupted"), b"uncommitted")?;
        assert!(!pointer.exists());
    }
    opts.action = Action::Build;
    let original = execute(&opts, &jobs)?;
    assert_eq!(original["reused"], 1);
    let old = regular(&pointer)?;
    let stationary = opts
        .store
        .join("objects")
        .join(&jobs[1].key)
        .join("station.parquet");
    let untouched = (stationary.metadata()?.modified()?, hash_file(&stationary)?);
    let first_key = jobs[0].key.clone();
    jobs[0].site["name"] = json!("Fixture metadata revision");
    jobs[0].key = jobs[0].identity();
    assert_ne!(first_key, jobs[0].key);
    let second = execute(&opts, &jobs)?;
    assert_eq!(second["missing"], 1);
    assert_eq!(second["reused"], 1);
    assert_ne!(original["release_id"], second["release_id"]);
    assert_eq!(regular(&previous)?, old);
    let next = regular(&pointer)?;
    let released = opts
        .store
        .join("releases")
        .join(second["release_id"].as_str().unwrap())
        .join("stations/GHCN-USW00000209.parquet");
    let reader =
        cligen_hourly_parquet::StationReader::open(fs::File::open(&released)?, Default::default())?;
    assert_eq!(reader.metadata().station.name, "Fixture metadata revision");
    // A malformed pointer must never displace the previous valid pointer.
    fs::remove_file(&pointer)?;
    fs::write(&pointer, b"invalid")?;
    assert_eq!(execute(&opts, &jobs)?["missing"], 0);
    assert_eq!(regular(&pointer)?, next);
    assert_eq!(regular(&previous)?, old);
    // Corrupt just one object without touching any input or shared inode.
    let damaged = opts
        .store
        .join("objects")
        .join(&jobs[0].key)
        .join("station.parquet");
    fs::remove_file(&damaged)?;
    fs::write(&damaged, b"bad")?;
    opts.action = Action::Verify;
    assert!(execute(&opts, &jobs).is_err());
    opts.action = Action::Build;
    assert_eq!(execute(&opts, &jobs)?["missing"], 1);
    fs::remove_file(&released)?;
    assert_eq!(execute(&opts, &jobs)?["missing"], 0);
    assert_eq!(hash_file(&damaged)?, hash_file(&released)?);
    opts.action = Action::Verify;
    execute(&opts, &jobs)?;
    // Reject a dependency mismatch before promotion.
    jobs[0].item["sha256"] = json!("0".repeat(64));
    jobs[0].key = jobs[0].identity();
    opts.action = Action::Build;
    assert!(execute(&opts, &jobs).is_err());
    assert_eq!(regular(&pointer)?, next);
    assert_eq!(
        untouched,
        (stationary.metadata()?.modified()?, hash_file(&stationary)?)
    );
    Ok(())
}
