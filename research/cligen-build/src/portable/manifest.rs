//! Content-addressed inventory. Only relative, regular files are legal payloads.
use super::*;
use rayon::prelude::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

const VERSION: &str = "cligen-snapshot-v1";
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub snapshot_id: String,
    pub content: Content,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Content {
    schema: String,
    pub scope: String,
    b0_source_id: String,
    parent: Option<String>,
    usage: String,
    groups: BTreeMap<String, Group>,
    daily: Option<Value>,
    calendar: Value,
    receipts: Value,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    role: String,
    producer: String,
    interpretation: String,
    b0_sha256: String,
    files: usize,
    bytes: u64,
    inventory: Entry,
}

fn id(content: &Content) -> Result<String> {
    Ok(format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(content)?)
    ))
}

pub fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut out = fs::File::create_new(path)?;
    serde_json::to_writer(&mut out, value)?;
    out.sync_all()?;
    Ok(())
}

pub fn create(
    root: &Path,
    mut files: Vec<Entry>,
    daily: Option<Value>,
    parent: Option<String>,
) -> Result<Manifest> {
    let pin = migrate::pin();
    let full = parent.is_none();
    let (receipts, absent) = catalog::receipts(root, &files, full)?;
    if full {
        write_json(&root.join(catalog::ABSENT), &absent)?;
        files.push(Entry::measure(root, catalog::ABSENT)?);
    }
    files.sort_unstable_by(|a, b| a.path.cmp(&b.path));
    fs::create_dir(root.join("inventory"))?;
    let mut groups = BTreeMap::new();
    let mut total = 0;
    for d in pin.dependencies {
        let prefix = format!("data/{}/", d.id);
        let members: Vec<_> = files
            .iter()
            .filter(|f| f.path.starts_with(&prefix))
            .collect();
        if members.is_empty() {
            ensure!(!full, "empty {}", d.id);
            continue;
        }
        total += members.len();
        let name = format!("inventory/{}.json", d.id);
        write_json(&root.join(&name), &members)?;
        let inventory = Entry::measure(root, &name)?;
        let interpretation = catalog::interpretation(&d.id).to_owned();
        groups.insert(
            d.id,
            Group {
                role: d.role,
                producer: d.producer,
                interpretation,
                b0_sha256: d.sha256,
                files: members.len(),
                bytes: members.iter().map(|f| f.bytes).sum(),
                inventory,
            },
        );
    }
    ensure!(total == files.len(), "unclassified inputs");
    let content = Content {
        schema: VERSION.into(),
        scope: if full { "full" } else { "relocation-sample" }.into(),
        b0_source_id: pin.snapshot_id,
        parent,
        groups,
        daily,
        receipts,
        calendar: catalog::calendar(root)?,
        usage: "Local research snapshot. No redistribution grant. Preserve source notices and review provider terms before sharing.".into(),
    };
    let manifest = Manifest {
        snapshot_id: id(&content)?,
        content,
    };
    write_json(&root.join("snapshot.json"), &manifest)?;
    Ok(manifest)
}

fn validate_names(group: &str, list: &[Entry]) -> Result<()> {
    let mut prev = "";
    let prefix = format!("data/{group}/");
    for e in list {
        ensure!(
            e.path.starts_with(&prefix)
                && e.path.as_str() > prev
                && e.path.split('/').all(|p| !matches!(p, "" | "." | ".."))
                && !e.path.contains(['\\', '\0', '\n', '\r'])
                && e.sha256.len() == 64
                && e.sha256.bytes().all(|c| c.is_ascii_hexdigit()),
            "invalid, unordered or duplicate input {}",
            e.path
        );
        prev = &e.path;
    }
    Ok(())
}
pub fn load(root: &Path, expected: Option<&str>) -> Result<(Manifest, Vec<Entry>)> {
    let manifest: Manifest = read(&root.join("snapshot.json"))?;
    let c = &manifest.content;
    let pin = migrate::pin();
    let full = c.scope == "full";
    ensure!(
        c.schema == VERSION
            && c.b0_source_id == pin.snapshot_id
            && manifest.snapshot_id == id(c)?
            && expected.is_none_or(|v| v == manifest.snapshot_id),
        "snapshot identity mismatch"
    );
    ensure!(
        (full
            && c.parent.is_none()
            && c.daily.is_some()
            && c.groups.len() == pin.dependencies.len())
            || (c.scope == "relocation-sample" && c.parent.is_some() && c.daily.is_none()),
        "invalid snapshot scope"
    );
    let mut entries = Vec::new();
    for (name, g) in &c.groups {
        let d = pin
            .dependencies
            .iter()
            .find(|d| d.id == *name)
            .context("unknown group")?;
        ensure!(
            g.b0_sha256 == d.sha256
                && g.role == d.role
                && g.producer == d.producer
                && g.inventory.path == format!("inventory/{name}.json"),
            "invalid group {name}"
        );
        g.inventory.check(root)?;
        let list: Vec<Entry> = read(&root.join(&g.inventory.path))?;
        validate_names(name, &list)?;
        ensure!(
            list.len() == g.files
                && list.iter().map(|e| e.bytes as u128).sum::<u128>() == g.bytes as u128,
            "totals differ for {name}"
        );
        if full {
            let expected = match name.as_str() {
                "ghcn.daily" => 44,
                "snotel.catalog" => d.files + 1,
                "snotel.primary" => d.files - 1,
                "snotel.supplement" => d.files - 5,
                _ => d.files,
            };
            ensure!(list.len() == expected, "incomplete group {name}");
        }
        entries.extend(list);
    }
    if !full {
        ensure!(
            entries
                .iter()
                .map(|e| e.path.as_str())
                .collect::<BTreeSet<_>>()
                == catalog::SAMPLE.iter().copied().collect(),
            "unexpected sample"
        );
    }
    Ok((manifest, entries))
}

pub fn validate_payloads(root: &Path, list: &[Entry]) -> Result<()> {
    let errors: Vec<_> = list
        .par_iter()
        .filter_map(|e| {
            e.check(root)
                .err()
                .map(|err| format!("{} expected {}: {err:#}", e.path, e.sha256))
        })
        .collect();
    ensure!(
        errors.is_empty(),
        "restore {} file(s)\n{}",
        errors.len(),
        errors.join("\n")
    );
    Ok(())
}

pub fn report(manifest: &Manifest) -> Value {
    let c = &manifest.content;
    json!({
        "schema": VERSION,
        "scope": c.scope,
        "snapshot_id": manifest.snapshot_id,
        "b0_source_id": c.b0_source_id,
        "parent": c.parent,
        "groups": c.groups.len(),
        "files": c.groups.values().map(|g|g.files).sum::<usize>(),
        "bytes": c.groups.values().map(|g|g.bytes).sum::<u64>(),
        "calendar": c.calendar,
        "daily": c.daily,
        "receipts": c.receipts,
    })
}
pub fn check_layout(root: &Path, m: &Manifest, entries: &[Entry]) -> Result<()> {
    layout::check(
        root,
        entries,
        m.content.groups.values().map(|g| g.inventory.path.clone()),
    )
}

pub fn verify(root: &Path, expected: Option<&str>) -> Result<Value> {
    let (m, entries) = load(root, expected)?;
    validate_payloads(root, &entries)?;
    check_layout(root, &m, &entries)?;
    let full = m.content.scope == "full";
    let (receipts, absent) = catalog::receipts(root, &entries, full)?;
    ensure!(receipts == m.content.receipts, "receipt counts changed");
    if full {
        ensure!(
            read::<Vec<String>>(&root.join(catalog::ABSENT))? == absent,
            "AWDB missing job list changed"
        );
    }
    ensure!(
        catalog::calendar(root)? == m.content.calendar,
        "calendar changed"
    );
    Ok(report(&m))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_paths_and_duplicates() {
        let entry = |p: &str| Entry {
            path: p.into(),
            bytes: 0,
            sha256: "a".repeat(64),
        };
        for bad in [
            "data/x/../leak",
            "/absolute",
            "data/y/site",
            "data/x//a",
            "data/x/.",
        ] {
            assert!(validate_names("x", &[entry(bad)]).is_err());
        }
        assert!(validate_names("x", &[entry("data/x/A"), entry("data/x/A")]).is_err());
        validate_names("x", &[entry("data/x/A"), entry("data/x/B")]).unwrap();
    }
}
