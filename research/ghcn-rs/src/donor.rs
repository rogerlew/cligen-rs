//! Trusted export of five short-window development gauges. No target reports.
use super::*;
const START: usize = 341888;
const LEN: usize = 26304;
// Station, accepted hours independently counted from gaps, frozen block digest.
const GAUGES: [(&str, usize, &str); 5] = [
    (
        "USW00024157",
        26068,
        "7144394a6805b52e1b2d569c46042f542d4bddd2529df0de8744ccf54c0c9f68",
    ),
    (
        "USW00094176",
        26048,
        "81be86600c789137522f8501ffb22a06ffc5960ce85d5e2dbf936dff8d36b9be",
    ),
    (
        "USW00094119",
        26054,
        "5262842444bb7c69f330f0b572ec9b75caa839bceb50492a6992d1273043cafb",
    ),
    (
        "USW00024149",
        25934,
        "ef60e6422044286855f9d3ef80318223e44f730160e029d99c60a16ad4405630",
    ),
    (
        "USW00024154",
        26113,
        "cf29e588f3afb5edc5428a628be754d7484dc5dabeda34e9654aa904f0ad5701",
    ),
];

pub fn export(hourly: &Path, output: &Path) -> Result<()> {
    let ids = GAUGES.map(|(id, _, _)| id.to_owned());
    let sources = inventory(hourly, &ids)?;
    let data = GAUGES
        .par_iter()
        .map(|&(id, accepted, want)| -> Result<Vec<u8>> {
            let mut station = Station::new();
            for f in sources
                .get(id)
                .context("missing source")?
                .iter()
                .filter(|f| (2019..=2022).contains(&f.year))
            {
                station.ingest(f, id)?;
            }
            let mut x = screen::pilot_rain(station, START, START + LEN);
            ensure!(
                x.iter().filter(|x| x.is_finite()).count() == accepted
                    && 100 * accepted >= 95 * LEN,
                "{id} window mismatch"
            );
            let blocks = fs::read(
                hourly
                    .join("national/mask-1397b0e217b4e086/dev")
                    .join(id)
                    .join("blocks.csv"),
            )?;
            ensure!(format!("{:x}", Sha256::digest(&blocks)) == want);
            for row in csv::ReaderBuilder::new()
                .has_headers(false)
                .from_reader(blocks.as_slice())
                .records()
            {
                let row = row?;
                ensure!(&row[0] == id && &row[3] == "dev");
                let a = row[1].parse::<usize>()?;
                let b = a + row[2].parse::<usize>()?;
                if a < START + LEN && b > START {
                    x[a.max(START) - START..b.min(START + LEN) - START].fill(f64::NAN);
                }
            }
            let mut buffer = id.as_bytes().to_vec();
            eprintln!(
                "{id} {accepted} accepted, {} visible",
                x.iter().filter(|v| v.is_finite()).count()
            );
            for value in x {
                buffer.extend(value.to_le_bytes());
            }
            Ok(buffer)
        })
        .collect::<Result<Vec<_>>>()?
        .concat();
    let mut file = File::create_new(output)?;
    file.write_all(&data)?;
    eprintln!("export {:x}", Sha256::digest(&data));
    Ok(())
}
