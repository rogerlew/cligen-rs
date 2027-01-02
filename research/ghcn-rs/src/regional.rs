//! Three-year development-only supplement to the full-record rain graph.
use super::*;

const EDGES: &str = include_str!(
    "../../../docs/work-packages/20261228-ghcnh-imputation/artifacts/regional-edges.csv"
);
const BLOCKS: &str = include_str!(
    "../../../docs/work-packages/20261228-ghcnh-imputation/artifacts/regional-blocks.csv"
);
const START: usize = 341888;
const END: usize = 368192;
pub fn export(root: &Path, out: &Path) -> Result<()> {
    let mut expected = BTreeMap::new();
    let mut targets = std::collections::BTreeSet::new();
    for row in csv::Reader::from_reader(EDGES.as_bytes()).records() {
        let r = row?;
        targets.insert(r[0].to_string());
        if r[3].parse::<bool>()? {
            continue;
        }
        let n = r[4].parse::<usize>()?;
        ensure!(n * 100 >= 95 * (END - START) && n <= END - START);
        ensure!(
            expected
                .insert(r[1].to_string(), n)
                .is_none_or(|old| old == n)
        );
    }
    let mut masks = BTreeMap::new();
    for row in csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(BLOCKS.as_bytes())
        .records()
    {
        let r = row?;
        ensure!(masks.insert(r[0].to_owned(), r[1].to_owned()).is_none());
    }
    let ids: Vec<_> = expected.keys().cloned().collect();
    ensure!(ids.len() == 85 && masks.keys().eq(expected.keys()));
    ensure!(
        ids.iter()
            .all(|id| mask::role(id) == "dev" && !targets.contains(id))
    );
    let sources = inventory(root, &ids)?;
    let buffers = ids
        .par_iter()
        .map(|id| -> Result<Vec<u8>> {
            let path = root
                .join("national/mask-1397b0e217b4e086/dev")
                .join(id)
                .join("blocks.csv");
            ensure!(path.symlink_metadata()?.is_file());
            let blocks = fs::read(path)?;
            ensure!(format!("{:x}", Sha256::digest(&blocks)) == masks[id]);
            let mut station = Station::new();
            for file in sources
                .get(id)
                .context("missing source")?
                .iter()
                .filter(|f| (2019..=2022).contains(&f.year))
            {
                station.ingest(file, id)?;
            }
            let mut x = screen::pilot_rain(station, START, END);
            ensure!(
                x.iter().filter(|v| v.is_finite()).count() == expected[id],
                "unexpected coverage {id}"
            );
            for row in csv::ReaderBuilder::new()
                .has_headers(false)
                .from_reader(blocks.as_slice())
                .records()
            {
                let r = row?;
                ensure!(&r[0] == id && &r[3] == "dev");
                let a = r[1].parse::<usize>()?;
                let b = a + r[2].parse::<usize>()?;
                ensure!(a < b && b <= HOURS);
                if a < END && b > START {
                    x[a.max(START) - START..b.min(END) - START].fill(f64::NAN);
                }
            }
            let mut bytes = id.as_bytes().to_vec();
            for v in x {
                bytes.extend(v.to_le_bytes());
            }
            Ok(bytes)
        })
        .collect::<Result<Vec<_>>>()?
        .concat();
    File::create_new(out)?.write_all(&buffers)?;
    eprintln!(
        "{} short-window gauges, {:x}",
        ids.len(),
        Sha256::digest(&buffers)
    );
    Ok(())
}
