//! A5 extension of the I2 USCRN reader and the A1 measured-MX comparator.
use super::*;
use flate2::read::GzDecoder;
use std::{collections::BTreeMap, io::Read, path::PathBuf};
fn begin() -> NaiveDate {
    date(2006, 1, 1)
}
fn days_until(dt: NaiveDate) -> usize {
    (dt - begin()).num_days() as usize
}
fn timestamp(s: &str) -> i64 {
    let num = |i| s[i..i + 2].parse::<u32>().unwrap();
    let (h, m) = (num(9), num(11));
    assert!(h < 24 && m < 60 && m % 5 == 0);
    let dt = date(s[..4].parse().unwrap(), num(4), num(6));
    (dt - begin()).num_days() * 1440 + (h * 60 + m) as i64
}
fn tenth(s: &str) -> i32 {
    let v = s.trim().parse::<f64>().unwrap() * 10.;
    assert!((v - v.round()).abs() < 1e-5);
    v.round() as i32
}
struct Annual {
    path: PathBuf,
    size: usize,
    y: i32,
}
fn archive(out: &Path, early: bool, validate: bool) -> BTreeMap<String, Vec<Annual>> {
    let root = out.join("noaa");
    let mut files = BTreeMap::<String, Vec<Annual>>::new();
    for line in fs::read_to_string(root.join("selected")).unwrap().lines() {
        let a: Vec<_> = line.split_whitespace().collect();
        let source = if validate {
            root.join(if a[0].parse::<i32>().unwrap() < 2019 {
                "early"
            } else {
                "late"
            })
        } else if early {
            root.join("files")
        } else {
            root.clone()
        };
        let path = source.join(format!("{}.gz", a[1]));
        let mut id = [0; 5];
        GzDecoder::new(File::open(&path).unwrap())
            .read_exact(&mut id)
            .unwrap();
        let name = format!("US{}", std::str::from_utf8(&id).unwrap());
        files.entry(name).or_default().push(Annual {
            path,
            size: a[2].parse().unwrap(),
            y: a[0].parse().unwrap(),
        });
    }
    files
}
fn load(
    line: &str,
    files: &BTreeMap<String, Vec<Annual>>,
    input: &Path,
    early: bool,
    validate: bool,
) -> Site {
    let v: Vec<_> = line.split_whitespace().collect();
    let id = v[0];
    let offset: i64 = v[1].parse().unwrap();
    let lat: f64 = v[2].parse().unwrap();
    let lon: f64 = v[3].parse().unwrap();
    assert!((-10..=-5).contains(&offset));
    let h = days_until(date(2019, 1, 1)) * 24;
    let h = if validate { h + 61368 } else { h };
    let mut last = vec![-9999; h];
    let mut rain = vec![-1; h * 12];
    let mut air = vec![i32::MAX; h];
    let mut count = vec![0u8; h];
    let mut shifted = 0;
    if let Some(group) = files.get(id) {
        for file in group {
            let mut txt = String::with_capacity(file.size);
            GzDecoder::new(File::open(&file.path).unwrap())
                .read_to_string(&mut txt)
                .unwrap();
            assert_eq!(txt.len(), file.size);
            let start = days_until(date(file.y, 1, 1)) * 1440;
            let stop = days_until(date(file.y + 1, 1, 1)) * 1440;
            for row in txt.lines() {
                assert!(row.len() == 134 && row.is_ascii() && row[..5] == id[2..]);
                let end = timestamp(&row[6..19]);
                assert!(end > start as i64 && end <= stop as i64);
                let i = (end / 5 - 1) as usize;
                let pos = |s: &str| s.trim().parse::<f64>().unwrap();
                if timestamp(&row[20..33]) != end + offset * 60
                    || (pos(&row[49..56]) - lat).abs() >= 0.025
                    || (pos(&row[41..48]) - lon).abs() >= 0.025
                {
                    shifted += 1;
                    continue;
                }
                assert_eq!(rain[i], -1);
                let p = tenth(&row[65..72]);
                rain[i] = if p < 0 { -2 } else { 10 * p };
                let t = tenth(&row[57..64]);
                air[i / 12] = air[i / 12].min(if (-900..=600).contains(&t) { t } else { -9999 });
                if i % 12 == 11 && (-900..=600).contains(&t) {
                    last[i / 12] = t;
                }
                count[i / 12] += 1;
            }
        }
    }
    if shifted > 0 {
        eprintln!("position/clock {id} excluded {shifted} bins")
    }
    for (t, n) in air.iter_mut().zip(count) {
        if n != 12 {
            *t = -9999;
        }
    }
    let n = if early {
        days_until(date(2018, 12, 29))
    } else if validate {
        let (p, t) = native(&input.join("native"), id, 61368);
        assert!(
            rain.ends_with(p.values()) && air.ends_with(t.values()),
            "I2 mismatch at {id}"
        );
        days_until(date(2026, 1, 1)) - 1
    } else {
        let (p, t) = native(input, id, 61368);
        rain.extend_from_slice(p.values());
        air.extend_from_slice(t.values());
        days_until(date(2026, 1, 1)) - 1
    };
    assert_eq!(n, if early { 4745 } else { 7304 });
    let mut bins = Vec::new();
    let mut details = String::from("station,ordinal,mh,proxy\n");
    let days = (0..n)
        .map(|i| {
            let h = i * 24 + (-offset) as usize;
            let dt = begin() + Days::new(i as u64);
            let mut d = measure(&rain[12 * h..12 * h + 288], &air[h..h + 24]);
            let mut proxy = false;
            if validate {
                let mut mh = 0;
                if d.complete() && d.rain > 0 {
                    proxy = true;
                    for (j, block) in rain[12 * h..12 * h + 288].chunks_exact(12).enumerate() {
                        let total = block.iter().sum::<i32>();
                        mh = mh.max(total);
                        if total > 0 && last[h + j] <= 30 {
                            proxy = false;
                        }
                    }
                }
                details += &format!("{id},{i},{mh},{proxy}\n");
            }
            if (early && d.warm()) || (validate && (d.warm() || proxy) && dt <= date(2022, 12, 28))
            {
                for &v in &rain[12 * h..12 * h + 288] {
                    bins.extend_from_slice(&u16::try_from(v).unwrap().to_le_bytes());
                }
            }
            d.year = dt.year();
            d.month = dt.month0() as usize;
            d.dom = dt.day();
            d
        })
        .collect();
    if validate {
        fs::write(input.join("extra").join(format!("{id}.csv")), details).unwrap();
    }
    if early || validate {
        fs::write(input.join("bins").join(id), bins).unwrap();
    }
    Site {
        id: id.into(),
        days,
    }
}
const PROBS: [f64; 9] = [0.01, 0.05, 0.10, 0.25, 0.50, 0.75, 0.90, 0.95, 0.99];
fn mx(s: &Site, scale: f64, endpoint: bool) -> Vec<String> {
    let end = days_until(date(2022, 12, 29));
    let inputs = models::inputs(&s.days[..end], models::Fold { test: 0, omit: 0 });
    let wi = models::scaled_ratios(&inputs, scale);
    let mut lines = Vec::new();
    for m in 0..12 {
        let Some(w) = wi[m] else { continue };
        let mut raw = models::accepted(m, w);
        raw.sort_unstable_by(f32::total_cmp);
        let support = [(m + 11) % 12, m, (m + 1) % 12]
            .map(|k| inputs[k].maxima.len())
            .into_iter()
            .min()
            .unwrap();
        let maxima = &inputs[m].maxima;
        let rate = maxima.iter().sum::<i32>() as f64 / maxima.len() as f64 * scale / 50.;
        let header = format!("{},{},{support},{rate},{w}", s.id, m + 1);
        let sample = |d: i32| {
            let r = (d as f64 / 2540.) as f32;
            let scale = |i: usize| models::scale(raw[i], r) as f64;
            let q = PROBS
                .map(|p| scale((p * 4096.).ceil() as usize - 1).to_string())
                .join(",");
            let mean = raw.iter().map(|&x| models::scale(x, r) as f64).sum::<f64>() / 4096.;
            let mut record = format!("{header},{d},{q},{mean}");
            if endpoint {
                let one = raw.iter().filter(|&&x| models::scale(x, r) == 1.).count() as f64 / 4096.;
                record += &format!(",{one}");
            }
            record
        };
        let mut depths: Vec<_> = s.days[days_until(date(2023, 1, 3))..]
            .iter()
            .filter(|d| d.warm() && d.month == m)
            .map(|d| d.rain)
            .collect();
        depths.sort_unstable();
        depths.dedup();
        lines.extend(depths.into_iter().map(sample));
        if matches!(s.id.as_str(), "US03047" | "US03055" | "US63831" | "US04237") && m % 3 == 0 {
            for mm in [5, 10, 25, 50, 75, 100, 125, 150] {
                let r = (mm as f64 / 25.4) as f32;
                let draws = (0..512)
                    .map(|i| format!("{:.7}", models::scale(raw[i * 8 + 3], r)))
                    .collect::<Vec<_>>()
                    .join(",");
                lines.push(format!("#{}|{}|{mm}|{}", s.id, m + 1, draws));
            }
        }
    }
    lines
}
fn stored(out: &Path, file: &str, sites_expected: usize) -> Vec<Site> {
    let mut sites = Vec::<Site>::new();
    let reader = ParquetRecordBatchReaderBuilder::try_new(File::open(out.join(file)).unwrap())
        .unwrap()
        .build()
        .unwrap();
    for b in reader {
        let b = b.unwrap();
        let numbers = |name: &str| {
            b.column_by_name(name)
                .unwrap()
                .as_any()
                .downcast_ref::<Int32Array>()
                .unwrap()
        };
        let ids = b
            .column_by_name("station")
            .unwrap()
            .as_any()
            .downcast_ref::<StringArray>()
            .unwrap();
        for i in 0..b.num_rows() {
            let id = ids.value(i);
            if sites.last().is_none_or(|s| s.id != id) {
                sites.push(Site {
                    id: id.into(),
                    days: Vec::new(),
                })
            }
            let val = |name| numbers(name).value(i);
            sites.last_mut().unwrap().days.push(Day {
                year: val("y"),
                month: val("m") as usize - 1,
                dom: val("dom") as u32,
                slots: val("slots"),
                phase: val("phase"),
                rain: val("depth"),
                peak: val("peak"),
                energy: 0.,
            });
        }
    }
    assert!(sites.len() == sites_expected && sites.iter().all(|s| s.days.len() == 7304));
    sites
}
pub(super) fn execute(mode: &str, input: &Path, out: &Path) {
    let early = mode == "forward-early";
    let validate = mode == "forward-a7";
    if early || validate || mode == "forward-fixture" {
        let files = archive(out, early, validate);
        let lines = fs::read_to_string(out.join("sites")).unwrap();
        let mut manifest = String::from("station,year,file,bytes,selected_site\n");
        for (id, group) in &files {
            let used = lines.lines().any(|s| s.starts_with(id));
            for f in group {
                manifest += &format!(
                    "{id},{},{},{},{used}\n",
                    f.y,
                    f.path.file_stem().unwrap().to_str().unwrap(),
                    f.size
                );
            }
        }
        fs::write(out.join("annual.csv"), manifest).unwrap();
        let sites: Vec<_> = lines
            .lines()
            .collect::<Vec<_>>()
            .par_iter()
            .map(|line| load(line, &files, input, early, validate))
            .collect();
        assert_eq!(
            sites.len(),
            if early {
                118
            } else if validate {
                159
            } else {
                143
            }
        );
        fixture(&sites, out);
    } else {
        let (file, number, prefix) = match mode {
            "forward-mx" => ("days.parquet", 143, "mx"),
            "forward-a7-mx" => ("masked.parquet", 159, "mx"),
            "forward-a7-adjusted" => ("hourly.parquet", 159, "adjusted"),
            _ => panic!("invalid mode"),
        };
        let factors: BTreeMap<String, f64> = if prefix == "adjusted" {
            fs::read_to_string(out.join("factors.csv"))
                .unwrap()
                .lines()
                .skip(1)
                .filter_map(|s| {
                    let v: Vec<_> = s.split(',').collect();
                    (!v[2].is_empty()).then(|| (v[0].to_owned(), v[2].parse().unwrap()))
                })
                .collect()
        } else {
            BTreeMap::new()
        };
        let all = stored(out, file, number);
        let lines: Vec<_> = all
            .par_iter()
            .map(|s| {
                if prefix == "adjusted" {
                    factors
                        .get(&s.id)
                        .map(|f| mx(s, *f / 2., true))
                        .unwrap_or_default()
                } else {
                    mx(s, 1., number == 159)
                }
            })
            .collect();
        let mut scores = String::from(
            "station,m,support,mx30,wi,depth,p01,p05,p10,p25,p50,p75,p90,p95,p99,expected\n",
        );
        if number == 159 {
            scores.pop();
            scores += ",at_one\n";
        }
        let mut samples = String::new();
        for row in lines.into_iter().flatten() {
            if let Some(rec) = row.strip_prefix('#') {
                samples += rec;
                samples.push('\n');
            } else {
                scores += &row;
                scores.push('\n');
            }
        }
        fs::write(out.join(format!("{prefix}.tmp")), scores).unwrap();
        fs::write(out.join(format!("{prefix}.samples")), samples).unwrap();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar() {
        assert_eq!(timestamp("20060101 0005"), 5);
        assert_eq!(timestamp("20060201 0000") - timestamp("20060131 1500"), 540);
        assert_eq!(
            timestamp("20120301 0000") - timestamp("20120228 0000"),
            2880
        );
        assert_eq!(days_until(date(2026, 1, 1)), 7305);
    }
}
