const MANIFEST: &str = "272ed20f3dc151f8e11b4abc9ebb7b0f02082fa1472852355bd08678758b4588";
const FIELDS: [&str; 6] = [
    "temperature",
    "precipitation",
    "dew_point_temperature",
    "relative_humidity",
    "wind_speed",
    "wind_direction",
];
const HOURS: usize = 403248;
struct Input {
    path: PathBuf,
    year: i32,
    rows: usize,
    bytes: u64,
    sha: String,
    etag: String,
}

fn inventory(root: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<Input>>> {
    let manifest = fs::read(root.join("manifest.csv"))?;
    ensure!(
        format!("{:x}", Sha256::digest(&manifest)) == MANIFEST,
        "unexpected manifest"
    );
    let mut counts = BTreeMap::new();
    for row in csv::Reader::from_path(root.join("receipts.csv"))?.records() {
        let row = row?;
        if !ids.is_empty() && !ids.iter().any(|s| s == &row[1]) {
            continue;
        }
        ensure!(
            counts
                .insert(
                    (row[1].to_owned(), row[0].to_owned()),
                    (
                        row[2].parse::<u64>()?,
                        row[4].parse::<usize>()?,
                        row[3].to_owned()
                    )
                )
                .is_none(),
            "duplicate receipt"
        );
    }
    let mut map: BTreeMap<String, Vec<Input>> = BTreeMap::new();
    for row in csv::Reader::from_reader(manifest.as_slice()).records() {
        let row = row?;
        if !ids.is_empty() && !ids.iter().any(|s| s == &row[1]) {
            continue;
        }
        let (bytes, rows, sha) = counts
            .remove(&(row[1].to_owned(), row[0].to_owned()))
            .context("missing receipt")?;
        ensure!(bytes == row[2].parse::<u64>()?, "size disagreement");
        let path = root
            .join("parquet")
            .join(&row[0])
            .join(Path::new(&row[4]).file_name().unwrap());
        map.entry(row[1].to_owned()).or_default().push(Input {
            path,
            year: row[0].parse()?,
            rows,
            bytes,
            sha,
            etag: row[3].to_owned(),
        });
    }
    ensure!(
        counts.is_empty()
            && (!ids.is_empty()
                || (map.len() == 5543
                    && map.values().flatten().map(|p| p.rows).sum::<usize>() == 3690678711)),
        "incomplete archive"
    );
    Ok(map)
}

fn write(path: &Path, mut df: DataFrame) -> Result<()> {
    ParquetWriter::new(File::create(path)?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}
