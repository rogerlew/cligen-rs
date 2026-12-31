//! One local writer. A committed station object is a restart boundary.
//! Release files are read-only hard links. Never write through a link.
use super::*;
use cligen_hourly_parquet::{Limits, StationReader};
use qp_bench::{input::Source, precision};
use source::Job;
use std::fs::{File, OpenOptions};
use std::io::{Cursor, Write};
use std::time::{SystemTime, UNIX_EPOCH};

const MARKER: &[u8] = b"cligen-hourly-store-v1\n";
pub fn ownership(root: &Path) -> Result<()> {
    if !root.try_exists()? {
        return Ok(());
    }
    directory(root)?;
    if fs::read_dir(root)?.next().is_some() {
        ensure!(
            regular(&root.join("store.version")).is_ok_and(|v| v == MARKER),
            "refuse nonempty foreign store"
        );
    }
    Ok(())
}
pub fn acquire(root: &Path) -> Result<File> {
    fs::create_dir_all(root)?;
    ownership(root)?;
    let marker = root.join("store.version");
    if !marker.try_exists()? {
        write(&marker, MARKER)?;
        sync(root)?
    }
    let path = root.join("writer.lock");
    ensure!(!path.is_symlink(), "linked lock");
    let f = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    fs2::FileExt::try_lock_exclusive(&f).context("hourly build already running")?;
    for key in ["objects", "releases", "work"] {
        let p = root.join(key);
        if !p.try_exists()? {
            fs::create_dir(&p)?
        }
        directory(&p)?;
    }
    Ok(f)
}
fn sync(p: &Path) -> Result<()> {
    File::open(p)?.sync_all()?;
    Ok(())
}
fn write(p: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = File::create_new(p)?;
    file.write_all(bytes)?;
    let mut mode = file.metadata()?.permissions();
    mode.set_readonly(true);
    file.set_permissions(mode)?;
    file.sync_all()?;
    Ok(())
}
fn stage(root: &Path, label: &str) -> Result<PathBuf> {
    let path = root.join("work").join(format!(
        "{}-{}-{label}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    fs::create_dir(&path)?;
    Ok(path)
}
fn atomic(root: &Path, path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = stage(root, "meta")?;
    write(&tmp.join("next"), bytes)?;
    fs::rename(tmp.join("next"), path)?;
    sync(path.parent().unwrap())?;
    fs::remove_dir(tmp)?;
    Ok(())
}
fn check_meta(job: &Job, reader: &StationReader) -> Result<()> {
    let m = reader.metadata();
    let st = &m.station;
    ensure!(
        st.first_utc_hour == job.first && st.end_utc_hour == job.end,
        "clock bounds"
    );
    ensure!(
        st.network == job.site["network"]
            && st.station == job.site["station"]
            && st.name == job.site["name"],
        "station metadata"
    );
    ensure!(
        st.offset_hours == job.site["offset_hours"]
            && st.latitude == job.site["latitude"]
            && st.longitude == job.site["longitude"]
            && st.elevation_m == job.site["elevation_m"],
        "station location"
    );
    let s = &m.source;
    ensure!(
        s.encoder_revision == REVISION
            && s.schema_id == job.info["source"]["schema_id"]
            && s.database_sha256 == job.info["source"]["file_sha256"]
            && s.release_id == job.info["release"]
            && s.input_manifest_sha256.as_deref() == job.item["sha256"].as_str(),
        "source identity"
    );
    let v = &s.methods;
    for (name, value) in [
        ("air", &v.air),
        ("moisture", &v.moisture),
        ("rain", &v.rain),
        ("wind", &v.wind),
        ("solar", &v.solar),
    ] {
        ensure!(
            value.as_str() == job.site[format!("{name}_model")],
            "source method {name}"
        );
    }
    Ok(())
}
fn validate(job: &Job, s: &Source, path: &Path) -> Result<Value> {
    let data = regular(path)?;
    let hash = sha(&data);
    let size = data.len() as u64;
    let reader = StationReader::open(Cursor::new(data.as_slice().to_vec()), Limits::default())?;
    check_meta(job, &reader)?;
    ensure!(
        reader.verify()? == (job.end - job.first) as u64,
        "decoded count"
    );
    let exact = precision::audit_v1(s, data.into())?;
    Ok(job.entry(&hash, size, exact))
}
pub fn cache(root: &Path, j: &Job, full: bool) -> Result<Value> {
    let dir = root.join("objects").join(&j.key);
    directory(&dir)?;
    let receipt = regular(&dir.join("receipt.json"))?;
    ensure!(
        sha(&receipt).as_bytes() == regular(&dir.join("receipt.sha256"))?,
        "receipt digest"
    );
    let v: Value = serde_json::from_slice(&receipt)?;
    let payload = dir.join("station.parquet");
    plain(&payload)?;
    let meta = payload.metadata()?;
    ensure!(meta.permissions().readonly(), "writable station");
    let expected = j.entry(
        &hash_file(&payload)?,
        meta.len(),
        v["exact_dates"].as_u64().context("exact dates")?,
    );
    ensure!(v == expected, "stale or corrupt object");
    if full {
        let s = Source::open(&j.dir, &j.item, &j.site)?;
        ensure!(validate(j, &s, &payload)? == v, "source verification");
    }
    Ok(v)
}
pub fn build(root: &Path, j: &Job, reserve: u64) -> Result<Value> {
    let dir = stage(root, &j.key)?;
    let s = Source::open(&j.dir, &j.item, &j.site)?;
    let path = dir.join("station.parquet");
    let data = precision::encode_v1(&s, SCHEMA, PROFILE, REVISION)?;
    ensure!(
        data.len() <= 4 << 20
            && (fs2::available_space(root)? >> 20)
                >= reserve + 16 + 4 * rayon::current_num_threads() as u64,
        "station budget or disk reserve"
    );
    write(&path, &data)?;
    let v = validate(j, &s, &path)?;
    ensure!(v["sha256"] == sha(&data), "staged bytes differ");
    let receipt = serde_json::to_vec(&v)?;
    write(&dir.join("receipt.json"), &receipt)?;
    write(&dir.join("receipt.sha256"), sha(&receipt).as_bytes())?;
    sync(&dir)?;
    let objects = root.join("objects");
    let dest = objects.join(&j.key);
    if dest.try_exists()? {
        directory(&dest)?;
        let bad = stage(root, "invalid")?;
        fs::rename(&dest, bad.join("object"))?;
    }
    fs::rename(&dir, dest)?;
    sync(&objects)?;
    Ok(v)
}
fn link(root: &Path, dir: &Path, v: &Value) -> Result<()> {
    let src = root
        .join("objects")
        .join(v["key"].as_str().unwrap())
        .join("station.parquet");
    let dst = dir.join(v["path"].as_str().unwrap());
    if dst.is_file()
        && !dst.is_symlink()
        && dst.metadata()?.permissions().readonly()
        && hash_file(&dst)? == v["sha256"]
    {
        return Ok(());
    }
    let stage = stage(root, v["key"].as_str().unwrap())?;
    let tmp = stage.join("station");
    fs::hard_link(src, &tmp)?;
    fs::rename(tmp, dst)?;
    fs::remove_dir(stage)?;
    Ok(())
}
fn files(dir: &Path, entries: &[Value]) -> Result<()> {
    directory(dir)?;
    directory(&dir.join("stations"))?;
    ensure!(
        fs::read_dir(dir)?.count() == 2
            && fs::read_dir(dir.join("stations"))?.count() == entries.len(),
        "release membership"
    );
    entries.par_iter().try_for_each(|v| -> Result<()> {
        let p = dir.join(v["path"].as_str().unwrap());
        ensure!(
            hash_file(&p)? == v["sha256"] && p.metadata()?.permissions().readonly(),
            "release payload {}",
            p.display()
        );
        Ok(())
    })
}
fn saved_pointer(root: &Path, current: &Path) -> Result<Vec<u8>> {
    let bytes = regular(current)?;
    let value: Value = serde_json::from_slice(&bytes)?;
    let id = value["release_id"].as_str().context("release ID")?;
    ensure!(
        id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()),
        "release ID"
    );
    ensure!(
        value["catalog"] == format!("releases/{id}/catalog.json"),
        "catalog path"
    );
    let dir = root.join("releases").join(id);
    directory(&dir)?;
    ensure!(
        hash_file(&dir.join("catalog.json"))? == id,
        "catalog digest"
    );
    Ok(bytes)
}
pub fn publish(
    root: &Path,
    catalog: &[u8],
    entries: &[Value],
    action: Action,
    reserve: u64,
) -> Result<(String, bool)> {
    let id = sha(catalog);
    let releases = root.join("releases");
    let dest = releases.join(&id);
    let current = root.join("current.json");
    let pointer = serde_json::to_vec(
        &json!({"release_id":id,"catalog":format!("releases/{id}/catalog.json")}),
    )?;
    let matches = |d: &Path| regular(&d.join("catalog.json")).is_ok_and(|b| b == catalog);
    let active = regular(&current).is_ok_and(|v| v == pointer);
    let valid = directory(&dest).is_ok() && matches(&dest) && files(&dest, entries).is_ok();
    if action == Action::Verify {
        ensure!(active && valid, "invalid publication or pointer")
    }
    if action != Action::Build || (active && valid) {
        return Ok((id, !active || !valid));
    }
    ensure!(
        (fs2::available_space(root)? >> 20) >= reserve + 16,
        "publication reserve"
    );
    if !valid {
        let new = !dest.try_exists()?;
        let dir = if new {
            stage(root, "release")?
        } else {
            dest.clone()
        };
        directory(&dir)?;
        let stations = dir.join("stations");
        if !stations.try_exists()? {
            fs::create_dir(&stations)?
        }
        directory(&stations)?;
        entries.par_iter().try_for_each(|v| link(root, &dir, v))?;
        sync(&stations)?;
        if !matches(&dir) {
            atomic(root, &dir.join("catalog.json"), catalog)?
        }
        ensure!(matches(&dir), "catalog verification");
        files(&dir, entries)?;
        sync(&dir)?;
        if new {
            fs::rename(&dir, &dest)?;
            sync(&releases)?
        }
    }
    if !active {
        if let Ok(previous) = saved_pointer(root, &current) {
            atomic(root, &root.join("previous.json"), &previous)?
        }
        atomic(root, &current, &pointer)?;
    }
    Ok((id, true))
}
