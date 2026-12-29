use super::*;
use std::ops::Range;
const REGIONS: [&str; 7] = ["AZ", "FL", "IA", "ME", "MT", "OR", "VA"];
const SPLITS: [&str; 4] = ["dev", "temporal", "spatial", "external"];

fn distance(a: &Gauge, b: &Gauge) -> f64 {
    let rad = |d: f64| d.to_radians();
    let hav = |d: f64| (rad(d) * 0.5).sin().powi(2);
    12742.
        * (hav(a.lat - b.lat) + rad(a.lat).cos() * rad(b.lat).cos() * hav(a.lon - b.lon))
            .sqrt()
            .asin()
}
fn partition(g: &Gauge, held: &[&Gauge]) -> &'static str {
    if g.network == "DWD" {
        "external"
    } else if g.network != "USCRN" {
        "outside"
    } else if REGIONS.contains(&g.state.as_str()) {
        "spatial"
    } else if held.iter().any(|s| distance(g, s) < 150.) {
        "buffer"
    } else {
        "by_year"
    }
}
fn assign(group: &'static str, range: &Range<usize>) -> &'static str {
    let cut = (date(2023, 1, 1) - epoch()).num_days() as usize * 24;
    if group != "by_year" {
        group
    } else if range.end <= cut - 48 {
        "dev"
    } else if range.start >= cut + 48 {
        "temporal"
    } else {
        "embargo"
    }
}
#[derive(Default)]
struct Audit {
    edge: usize,
    gap: usize,
    cold: usize,
    unknown: usize,
    embargo: usize,
    wet: usize,
}
/// Runs on observed fixed-hour data. Missing hours break support but
/// cannot provide a dry separator. Censor both exposed fragments.
fn candidates(h: &[i32], audit: &mut Audit) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut i = 0;
    while i < h.len() {
        if h[i] <= 0 {
            i += 1;
            continue;
        }
        let first = i;
        let mut last = i;
        i += 1;
        while i < h.len() && i - last <= 6 && h[i] >= 0 {
            if h[i] > 0 {
                last = i;
            }
            i += 1;
        }
        audit.wet += 1;
        if first < 6 || last + 7 > h.len() {
            audit.edge += 1;
            continue;
        }
        let r = first - 6..last + 7;
        if h[r.clone()].iter().all(|&v| v >= 0)
            && h[r.start..first]
                .iter()
                .chain(&h[last + 1..r.end])
                .all(|&v| v == 0)
        {
            ranges.push(r);
        } else {
            audit.gap += 1;
        }
    }
    ranges
}
fn liquid(d: &Data, h: &[i32], r: &Range<usize>, a: &mut Audit) -> bool {
    let mut min = 600;
    for i in r.clone().filter(|&i| h[i] > 0) {
        min = min.min(d.temp[i]);
        if d.site.network == "DWD" {
            min = min.min(d.temp[i + 1]);
        }
    }
    if min == UNKNOWN {
        a.unknown += 1;
        false
    } else if min <= 30 {
        a.cold += 1;
        false
    } else {
        true
    }
}
/// Depth in 0.01 mm and first and last maximizing starts in samples.
fn peak(x: &[i32], width: usize) -> (i32, i32, i32) {
    let mut sum = 0;
    let mut best = (-1, 0, 0);
    for (i, &v) in x.iter().enumerate() {
        sum += v;
        if i >= width {
            sum -= x[i - width];
        }
        if i + 1 < width {
            continue;
        }
        let t = (i + 1 - width) as i32;
        if sum > best.0 {
            best = (sum, t, t);
        } else if sum == best.0 {
            best.2 = t;
        }
    }
    best
}
#[derive(Default)]
struct Pairs {
    start: Vec<i32>,
    fixed: Vec<Series>,
    native: Vec<Series>,
    five: Vec<Series>,
    p30: Vec<i32>,
    p60: Vec<i32>,
    t30: Vec<i32>,
    last30: Vec<i32>,
    p30_5: Vec<i32>,
    p60_5: Vec<i32>,
}
impl Pairs {
    fn add(&mut self, d: &Data, h: &[i32], r: Range<usize>) -> Result<()> {
        let n = d.per_hour();
        let x = &d.rain[r.start * n..r.end * n];
        let hours = &h[r.clone()];
        let five: Vec<i32> = x.chunks_exact(n / 12).map(|a| a.iter().sum()).collect();
        ensure!(
            x.iter().all(|v| *v >= 0)
                && five
                    .chunks_exact(12)
                    .map(|a| a.iter().sum::<i32>())
                    .eq(hours.iter().copied())
        );
        let (a, t, last) = peak(x, n / 2);
        let b = peak(x, n).0;
        let c = peak(&five, 6).0;
        let f = peak(&five, 12).0;
        let max = *hours.iter().max().unwrap();
        let pair = hours.windows(2).map(|p| p[0] + p[1]).max().unwrap();
        ensure!(
            a <= b
                && max <= b
                && b <= pair
                && b <= 2 * a
                && c <= a
                && f <= b
                && f >= max
                && f <= 2 * c
                && max > 0
        );
        self.start.push(r.start as i32);
        self.fixed.push(Series::new("".into(), hours));
        self.native.push(Series::new("".into(), x));
        self.five.push(Series::new("".into(), five));
        self.p30.push(a);
        self.p60.push(b);
        self.t30.push(t * (60 / n as i32));
        self.last30.push(last * (60 / n as i32));
        self.p30_5.push(c);
        self.p60_5.push(f);
        Ok(())
    }
    fn save(self, dir: &Path, id: &str, split: &str) -> Result<usize> {
        let n = self.start.len();
        if n > 0 {
            let filename = format!("{id}.parquet");
            write(
                &dir.join("hourly").join(split).join(&filename),
                df!("start_hour"=>&self.start,"depth"=>self.fixed)?,
            )?;
            write(
                &dir.join("reference").join(split).join(filename),
                df!(
                "start_hour"=>self.start,"native"=>self.native,"five"=>self.five,"p30"=>self.p30,
                "p60"=>self.p60,"first30_min"=>self.t30,"last30_min"=>self.last30,
                "p30_five"=>self.p30_5,"p60_five"=>self.p60_5)?,
            )?;
        }
        Ok(n)
    }
}
fn station(src: &Path, out: &Path, g: &Gauge, held: &[&Gauge]) -> Result<String> {
    let group = partition(g, held);
    let mut bins: BTreeMap<_, Pairs> = SPLITS.into_iter().map(|k| (k, Pairs::default())).collect();
    let mut a = Audit::default();
    if !matches!(group, "outside" | "buffer") {
        let network = if group == "external" { "de" } else { "us" };
        let d = load(&src.join(network), g.clone())?;
        let h = d.hourly();
        for r in candidates(&h, &mut a) {
            if !liquid(&d, &h, &r, &mut a) {
                continue;
            }
            let split = assign(group, &r);
            if split == "embargo" {
                a.embargo += 1;
                continue;
            }
            bins.get_mut(split).unwrap().add(&d, &h, r)?;
        }
    }
    let mut count = 0;
    let mut line = format!(
        "{},{group},{},{},{},{},{},{}",
        g.id, a.wet, a.edge, a.gap, a.unknown, a.cold, a.embargo
    );
    for k in SPLITS {
        let n = bins.remove(k).unwrap().save(out, &g.id, k)?;
        line.push_str(&format!(",{n}"));
        count += n;
    }
    ensure!(a.wet == a.edge + a.gap + a.unknown + a.cold + a.embargo + count);
    Ok(line)
}
pub fn run(src: &Path, out: &Path) -> Result<()> {
    let mut sites = BTreeMap::new();
    for name in ["us", "de"] {
        for row in csv::Reader::from_path(src.join(name).join("inventory.csv"))?.records() {
            let r = row?;
            let g = Gauge {
                id: r[0].to_string(),
                network: r[1].to_string(),
                state: r[2].to_string(),
                lat: r[3].parse()?,
                lon: r[4].parse()?,
                offset: r[5].parse()?,
            };
            ensure!(sites.insert(g.id.clone(), g).is_none());
        }
    }
    ensure!(sites.len() == 184);
    let held: Vec<_> = sites
        .values()
        .filter(|s| s.network == "USCRN" && REGIONS.contains(&s.state.as_str()))
        .collect();
    for role in ["hourly", "reference"] {
        for k in SPLITS {
            fs::create_dir_all(out.join(role).join(k))?;
        }
    }
    let rows: Vec<String> = sites
        .values()
        .collect::<Vec<_>>()
        .par_iter()
        .map(|g| station(src, out, g, &held))
        .collect::<Result<_>>()?;
    let header = "station,role,fragments,edge,gap,no_temperature,cold_risk,embargo,dev,temporal,spatial,external";
    fs::write(
        out.join("events.csv"),
        format!("{header}\n{}\n", rows.join("\n")),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn site(network: &str) -> Gauge {
        Gauge {
            id: "test".into(),
            network: network.into(),
            state: "XX".into(),
            lat: 45.,
            lon: 0.,
            offset: 1,
        }
    }
    #[test]
    fn dry_gap_and_edges() {
        let mut h = [0; 32];
        h[6] = 10;
        h[12] = 5;
        assert_eq!(candidates(&h, &mut Audit::default()), vec![0..19]);
        h[13] = 10;
        h[12] = 0;
        assert_eq!(candidates(&h, &mut Audit::default()), vec![0..13, 7..20]);
        h[9] = MISSING;
        let mut a = Audit::default();
        assert!(candidates(&h, &mut a).is_empty());
        assert_eq!(a.gap, 2);
        let mut a = Audit::default();
        h[9] = 0;
        assert!(candidates(&h[1..19], &mut a).is_empty());
        assert_eq!(a.edge, 2);
    }
    #[test]
    fn embargo_and_geography() {
        let c = 1461 * 24;
        assert_eq!(assign("by_year", &(c - 61..c - 48)), "dev");
        assert_eq!(assign("by_year", &(c - 6..c + 7)), "embargo");
        assert_eq!(assign("by_year", &(c + 48..c + 61)), "temporal");
        let mut g = site("USCRN");
        g.state = "MT".into();
        let mut near = g.clone();
        near.state = "ID".into();
        assert_eq!(partition(&g, &[&g]), "spatial");
        assert_eq!(partition(&near, &[&g]), "buffer");
        near.lat -= 3.;
        assert_eq!(partition(&near, &[&g]), "by_year");
        assert_eq!(partition(&site("DWD"), &[&g]), "external");
    }
    #[test]
    fn leap_clock_and_masks() {
        let mut d = Data::new(site("USCRN"));
        d.rain.fill(0);
        let leap = ((date(2020, 2, 29) - epoch()).num_days() * 24) as usize;
        d.rain[12 * leap] = MISSING;
        let h = d.hourly();
        assert_eq!(h[leap], MISSING);
        assert_eq!(d.local_complete(&h), (82, 5)); // first local January partial
        d.site.offset = -8;
        assert_eq!(d.local_complete(&h), (82, 5)); // last local December partial
    }
    #[test]
    fn minute_truth_crosses_midnight() {
        let mut d = Data::new(site("DWD"));
        d.rain.fill(0);
        d.temp.fill(31);
        d.rain[1439] = 25;
        d.rain[1440] = 25;
        let h = d.hourly();
        let r = 17..31;
        assert!(liquid(&d, &h, &r, &mut Audit::default()));
        d.temp[25] = 30;
        assert!(!liquid(&d, &h, &r, &mut Audit::default()));
        let mut p = Pairs::default();
        p.add(&d, &h, r).unwrap();
        assert_eq!((p.p30[0], p.p60[0], p.p30_5[0]), (50, 50, 50));
        assert_eq!((p.t30[0], p.last30[0]), (391, 419));
    }
}
