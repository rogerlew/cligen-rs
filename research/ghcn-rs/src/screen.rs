use super::*;
use chrono::NaiveDate;
use std::io::BufWriter;

#[derive(Clone, Copy)]
struct Time {
    hour: usize,
    sec: i32,
}

impl Time {
    fn nearest(self) -> (usize, i32) {
        let next = self.sec > 1800 || (self.sec == 1800 && self.hour % 2 == 1);
        let delta = if next { self.sec - 3600 } else { self.sec };
        // Smaller absolute offsets win, then prefer the later observation.
        (
            self.hour + usize::from(next),
            3602 - 2 * delta.abs() + i32::from(delta >= 0),
        )
    }
}

fn times(column: &Column, year: i32) -> Result<Vec<Time>> {
    let epoch = NaiveDate::from_ymd_opt(1980, 1, 1).unwrap();
    let mut previous = None;
    let mut base = 0;
    let mut result = Vec::with_capacity(column.len());
    for raw in column.str()?.iter() {
        let raw = raw.context("missing date")?;
        let t = raw.as_bytes();
        ensure!(
            t.len() == 19 && t[10] == b'T' && t[13] == b':' && t[16] == b':',
            "bad timestamp {raw}"
        );
        let pair = |i: usize| -> Result<i32> {
            let a = t[i].wrapping_sub(b'0');
            let b = t[i + 1].wrapping_sub(b'0');
            ensure!(a < 10 && b < 10, "bad timestamp {raw}");
            Ok(i32::from(a * 10 + b))
        };
        if previous != Some(&t[..10]) {
            ensure!(
                100 * pair(0)? + pair(2)? == year && t[4] == b'-' && t[7] == b'-',
                "unexpected date {raw}"
            );
            let d = NaiveDate::from_ymd_opt(year, pair(5)? as u32, pair(8)? as u32)
                .context("invalid day")?;
            base = (d - epoch).num_days() as usize * 24;
            previous = Some(&t[..10]);
        }
        let (h, m, s) = (pair(11)?, pair(14)?, pair(17)?);
        ensure!(h < 24 && m < 60 && s < 60, "invalid time {raw}");
        result.push(Time {
            hour: base + h as usize,
            sec: m * 60 + s,
        });
    }
    Ok(result)
}

#[derive(Default)]
struct Channel {
    values: Vec<f64>,
    rank: Vec<i32>,
}
impl Channel {
    fn observe(&mut self, i: usize, rank: i32, val: f64) {
        if i >= HOURS {
            return;
        }
        if self.rank.is_empty() {
            self.rank = vec![0; HOURS];
            self.values = vec![f64::NAN; HOURS];
        }
        if rank > self.rank[i] || (self.rank[i] == rank && self.values[i].is_nan()) {
            self.rank[i] = rank;
            self.values[i] = val;
        }
    }
}
fn quality(source: &str, q: &str) -> bool {
    q.is_empty()
        || match source {
            "313" | "314" | "315" | "322" | "335" | "343" | "344" | "346" => {
                matches!(q, "0" | "1" | "4" | "5" | "9")
            }
            "220" | "221" | "222" | "223" | "347" | "348" => q == "1",
            "345" => q == "0",
            _ => false,
        }
}
fn rain_measurement(s: &str, m: &str) -> bool {
    matches!(m, "" | "T")
        || (s == "382" && m == "01")
        || (m == "2"
            && matches!(
                s,
                "313"
                    | "314"
                    | "315"
                    | "322"
                    | "335"
                    | "343"
                    | "344"
                    | "346"
                    | "220"
                    | "221"
                    | "222"
                    | "223"
                    | "347"
                    | "348"
            ))
}

pub(super) struct Station {
    vars: [Channel; 6],
    ending: Channel,
}
impl Station {
    pub fn new() -> Self {
        Self {
            vars: Default::default(),
            ending: Default::default(),
        }
    }
    pub fn ingest(&mut self, file: &Input, id: &str) -> Result<()> {
        let mut cols = vec![
            "DATE".to_string(),
            "STATION".to_string(),
            "precipitation_Report_Type".into(),
            "precipitation_Measurement_Code".into(),
        ];
        for key in FIELDS {
            cols.extend([
                key.to_string(),
                format!("{key}_Quality_Code"),
                format!("{key}_Source_Code"),
            ]);
        }
        let data = fs::read(&file.path)?;
        ensure!(
            data.len() as u64 == file.bytes
                && format!("{:x}", Sha256::digest(&data)) == file.sha
                && format!("{:x}", md5::Md5::digest(&data)) == file.etag,
            "receipt mismatch"
        );
        let f = std::io::Cursor::new(data);
        let df = ParquetReader::new(f)
            .with_columns(Some(cols))
            .read_parallel(ParallelStrategy::None)
            .finish()?;
        ensure!(df.height() == file.rows, "report count mismatch");
        ensure!(
            df.column("STATION")?.str()?.iter().all(|s| s == Some(id)),
            "station mismatch"
        );
        let ts = times(df.column("DATE")?, file.year)?;
        for (k, name) in FIELDS.iter().enumerate() {
            let numeric = df.column(name)?.cast(&DataType::Float64)?;
            let values = numeric.f64()?;
            if values.null_count() == values.len() {
                continue;
            }
            let q = df.column(&format!("{name}_Quality_Code"))?.str()?;
            let src = df.column(&format!("{name}_Source_Code"))?.str()?;
            let report = df.column("precipitation_Report_Type")?.str()?;
            let measure = df.column("precipitation_Measurement_Code")?.str()?;
            for (j, x) in values.iter().enumerate() {
                let Some(x) = x else { continue };
                let t = ts[j];
                let s = src.get(j).unwrap_or("");
                let good = x.is_finite() && x != -9999. && quality(s, q.get(j).unwrap_or(""));
                if k == 1 {
                    let end = matches!(s, "345" | "382") && t.sec < 60;
                    let airport =
                        matches!(report.get(j).unwrap_or(""), "FM15" | "FM16" | "SA" | "SAO");
                    let ok = good && x >= 0. && rain_measurement(s, measure.get(j).unwrap_or(""));
                    if end && t.hour > 0 && !airport && ok {
                        self.ending.observe(t.hour - 1, t.sec + 1, x);
                    } else if airport && !end {
                        // A later failed report invalidates the earlier running total.
                        self.vars[k].observe(
                            t.hour,
                            t.sec + 1,
                            if ok && t.sec >= 2700 { x } else { f64::NAN },
                        );
                    }
                } else if good
                    && match k {
                        3 => (0.0..=100.).contains(&x),
                        4 => x >= 0.,
                        5 => (0.0..=360.).contains(&x),
                        _ => true,
                    }
                {
                    let (i, rank) = t.nearest();
                    self.vars[k].observe(i, rank, x);
                }
            }
        }
        Ok(())
    }
    pub fn save(mut self, sid: &str, path: &Path) -> Result<()> {
        for (i, x) in self.ending.values.into_iter().enumerate() {
            if x.is_finite() {
                self.vars[1].observe(i, 7200, x)
            }
        }
        let mut q = BufWriter::new(File::create(path.join("quality.csv"))?);
        let (mut codes, mut starts, mut widths) = (Vec::new(), Vec::new(), Vec::new());
        let (mut names, mut offsets, mut lists) = (Vec::new(), Vec::new(), Vec::new());
        for (k, channel) in self.vars.into_iter().enumerate() {
            let x = channel.values;
            let Some(first) = x.iter().position(|v| v.is_finite()) else {
                continue;
            };
            let last = x.iter().rposition(|v| v.is_finite()).unwrap();
            let span = last + 1 - first;
            let (mut i, mut valid, mut longest, mut long) = (first, span, 0, 0);
            while i <= last {
                if x[i].is_finite() {
                    i += 1;
                    continue;
                }
                let a = i;
                while x[i].is_nan() {
                    i += 1;
                }
                let len = i - a;
                codes.push(k as i32);
                starts.push(a as i32);
                widths.push(len as i32);
                valid -= len;
                longest = longest.max(len);
                if len >= 720 {
                    long += len
                }
            }
            let keep =
                valid >= 87660 && 10 * valid >= 9 * span && longest <= 2160 && 20 * long <= span;
            writeln!(
                q,
                "{sid},{},{first},{last},{span},{valid},{longest},{long},{keep}",
                FIELDS[k]
            )?;
            if keep {
                names.push(FIELDS[k]);
                offsets.push(first as i32);
                lists.push(
                    Float64Chunked::from_iter_options(
                        "".into(),
                        x[first..=last].iter().map(|&v| v.is_finite().then_some(v)),
                    )
                    .into_series(),
                );
            }
        }
        q.flush()?;
        if !codes.is_empty() {
            write(
                &path.join("gaps.parquet"),
                df!("k"=>codes,"a"=>starts,"n"=>widths)?,
            )?;
        }
        if !lists.is_empty() {
            write(
                &path.join("panels.parquet"),
                df!("element"=>names,"a"=>offsets,"vals"=>lists)?,
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounding_and_boundaries() {
        assert_eq!(Time { hour: 0, sec: 1800 }.nearest().0, 0);
        assert_eq!(Time { hour: 1, sec: 1800 }.nearest().0, 2);
        let mut c = Channel::default();
        c.observe(HOURS, 1, 1.);
        assert!(c.values.is_empty());
        c.observe(0, 45 * 60 + 1, 2.);
        c.observe(0, 55 * 60 + 1, f64::NAN);
        assert!(c.values[0].is_nan());
        assert!(!rain_measurement("382", "Z"));
        assert!(!rain_measurement("382", "06"));
        assert!(rain_measurement("382", "01"));
    }
}
