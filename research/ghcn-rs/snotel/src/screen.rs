//! Availability only. Calendar indices are local standard hours, end exclusive.
use super::*;
use chrono::Datelike;
use std::collections::BTreeMap;
use std::ops::Range;

#[path = "precip.rs"]
pub(crate) mod precip;
#[path = "temperature.rs"]
pub(crate) mod temperature;

const DAYS: usize = 16802;
const EPOCH: i32 = 87648;
const H: usize = DAYS * 24;
const LONG: usize = 720;
const BREAK: usize = 2160;

// Native inputs. Keep different ordinals and different reporting intervals separate.
const CHANNELS: &[(&str, &str, f64, f64)] = &[
    ("TOBS::1", "degF", -85., 140.),
    ("PREC::1", "in", 0., 400.),
    ("PRCP::1", "in", 0., 6.),
    ("RHUM::1", "pct", 0., 100.),
    ("RHUMV::1", "pct", 0., 100.),
    ("WSPDV::1", "mph", 0., 145.),
    ("WDIRV::1", "degree", 0., 360.),
    ("DPTP::1", "degF", -120., 110.),
    ("SRADV::1", "watt/m2", 0., 1500.),
    ("SWINV::1", "watt/m2", 0., 1500.),
    ("WTEQ::1", "in", 0., 400.),
    ("SNWD::1", "in", 0., 1200.),
    ("TOBS::99", "degF", -85., 140.),
    ("TOBS::2", "degF", -85., 140.),
    ("PREC::2", "in", 0., 400.),
    ("PRCP::1", "in", 0., 10.),
    ("TMIN::1", "degF", -85., 140.),
    ("TMAX::1", "degF", -85., 140.),
    ("WTEQ::1", "in", 0., 400.),
    ("SNWD::1", "in", 0., 1200.),
    ("PRCP::2", "in", 0., 10.),
];
const DAILY: usize = 15;

struct Site {
    id: String,
    days: Range<usize>,
    hours: Range<usize>,
    sources: Vec<(bool, String, String)>,
}

#[derive(Default)]
struct Signal {
    v: Vec<f64>,
    // Strongest accepted source flag for agreeing duplicates.
    grades: Vec<u8>,
    evidence: Vec<u8>,
    rows: usize,
    flagged: usize,
    nulls: usize,
    duplicate: usize,
    conflict: usize,
}
impl Signal {
    fn push(&mut self, t: usize, x: Option<f64>, qc: Option<&str>) {
        self.rows += 1;
        if !self.evidence.is_empty() {
            let level = if !x.is_some_and(f64::is_finite) {
                1
            } else if !matches!(qc, Some("V" | "C" | "E")) {
                2
            } else {
                3
            };
            self.evidence[t] = self.evidence[t].max(level);
        }
        if !matches!(qc, Some("V" | "C" | "E")) {
            self.flagged += 1;
            return;
        }
        let Some(x) = x.filter(|x| x.is_finite()) else {
            self.nulls += 1;
            return;
        };
        if !self.grades.is_empty() {
            let rank = match qc {
                Some("V") => 3,
                Some("C") => 2,
                _ => 1,
            };
            self.grades[t] = self.grades[t].max(rank);
        }
        let a = &mut self.v[t];
        if a.is_nan() {
            *a = x
        } else if *a == x {
            self.duplicate += 1
        } else if a.is_finite() {
            self.conflict += 1;
            *a = f64::INFINITY;
        }
    }
    fn get(&self, t: usize) -> f64 {
        self.v.get(t).copied().unwrap_or(f64::NAN)
    }
    fn apply_range(&mut self, k: usize) -> usize {
        let (_, _, lo, hi) = CHANNELS[k];
        let mut outside = 0;
        for x in &mut self.v {
            if !(*x >= lo && *x <= hi) {
                outside += usize::from(x.is_finite());
                *x = f64::NAN;
            }
        }
        outside
    }
    fn status(&self, t: usize) -> &'static str {
        if self.get(t).is_finite() {
            return "accepted";
        }
        match self.evidence.get(t).copied().unwrap_or(0) {
            0 => "no_row",
            1 => "null",
            2 => "flag",
            _ => "range_or_conflict",
        }
    }
}

fn load(site: &Site, data: &mut [Signal]) -> Result<()> {
    for (daily, name, request) in &site.sources {
        let receipt = Path::new(name);
        let parquet = receipt.with_extension("parquet");
        let raw = receipt
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("raw-json")
            .join(receipt.file_name().unwrap())
            .with_extension("json.zst");
        check_files(request, &raw, &parquet, receipt, false).with_context(|| name.clone())?;
        let meta: Value = serde_json::from_slice(&fs::read(receipt)?)?;
        let indices = if *daily {
            DAILY..CHANNELS.len()
        } else {
            0..DAILY
        };
        let mut segments = Vec::new();
        let mut offset = 0;
        for col in meta["returned"].as_array().context("missing series")? {
            let e = &col["element"];
            let code = csv_key(e)?;
            let len = col["rows"].as_u64().context("series size")? as usize;
            if let Some(k) = indices.clone().find(|&k| CHANNELS[k].0 == code) {
                ensure!(
                    e["storedUnitCode"] == CHANNELS[k].1,
                    "{} {code}: {:?}",
                    site.id,
                    e["storedUnitCode"]
                );
                segments.push((k, offset, len));
            }
            offset += len;
        }
        ensure!(meta["rows"] == offset && meta["station"] == site.id);
        if segments.is_empty() {
            continue;
        }
        // The packer emits contiguous series in receipt order. Read only the
        // three required columns and check the series boundaries against the keys.
        let df = ParquetReader::new(File::open(parquet)?)
            .with_columns(Some(
                ["element", "period", "value", "qc"]
                    .map(String::from)
                    .to_vec(),
            ))
            .read_parallel(ParallelStrategy::None)
            .finish()?;
        ensure!(df.height() == offset);
        let values = df.column("value")?.f64()?;
        let flags = df.column("qc")?.str()?;
        let periods = df.column("period")?.i32()?;
        let elements = df.column("element")?.str()?;
        for (k, off, n) in segments {
            if n == 0 {
                continue;
            }
            ensure!(
                elements.get(off) == Some(CHANNELS[k].0)
                    && elements.get(off + n - 1) == Some(CHANNELS[k].0)
            );
            let step = if *daily { 24 } else { 1 };
            let limit = if *daily { DAYS } else { H + 1 };
            let field = &mut data[k];
            if field.v.is_empty() {
                field.v = vec![f64::NAN; limit];
                if matches!(k, 0..=2 | 15..=17) {
                    field.grades = vec![0; limit];
                }
                if matches!(k, 0 | 1 | 15) {
                    field.evidence = vec![0; limit]
                }
            }
            for ((p, x), flag) in periods
                .slice(off as i64, n)
                .iter()
                .zip(values.slice(off as i64, n).iter())
                .zip(flags.slice(off as i64, n).iter())
            {
                let h = p.context("missing period")? - EPOCH;
                ensure!(h % step == 0);
                let t = (h / step) as usize;
                if t < limit {
                    field.push(t, x, flag)
                }
            }
        }
    }
    Ok(())
}

#[derive(Default)]
struct Events<'a> {
    id: Vec<&'a str>,
    field: Vec<&'static str>,
    kind: Vec<&'static str>,
    start: Vec<i32>,
    stop: Vec<i32>,
    valid: Vec<i32>,
    longest: Vec<i32>,
    long: Vec<i32>,
    step: Vec<i32>,
    interval: Vec<i32>,
    phase: Vec<i32>,
    scheduled: Vec<i32>,
    aligned: Vec<i32>,
}
#[derive(Default, Clone, Copy)]
struct Stats {
    valid: usize,
    longest: usize,
    long: usize,
    pattern: [i32; 4],
}
// Describe regular sampling, without changing eligibility or filling gaps.
fn cadence(x: &[bool], a: usize, valid: usize) -> [i32; 4] {
    if x.len() < 28 * 24 || valid == 0 {
        return [0; 4];
    }
    if valid * 10 >= x.len() * 9 {
        return [1, 0, x.len() as i32, valid as i32];
    }
    let mut hist = [0; 24];
    for (i, &ok) in x.iter().enumerate() {
        hist[(i + a) % 24] += usize::from(ok)
    }
    for p in [2, 3, 4, 6, 8, 12, 24] {
        for phase in 0..p {
            let observed: usize = hist.iter().skip(phase).step_by(p).sum();
            let expected = (x.len() - (phase + p - a % p) % p).div_ceil(p);
            if observed * 10 >= 9 * valid && observed * 10 >= 9 * expected {
                return [p as i32, phase as i32, expected as i32, observed as i32];
            }
        }
    }
    [0; 4]
}

fn hourly_era(mask: &mut [bool], months: &[usize]) {
    // Trim sparse ends only. Interior years stay in the denominator.
    let mut dense = months.windows(13).step_by(12).filter(|m| {
        let yr = &mask[m[0]..m[12]];
        yr.iter().filter(|&&x| x).count() * 10 >= yr.len() * 9
    });
    if let Some(first) = dense.next() {
        let last = dense.next_back().unwrap_or(first);
        mask[..first[0]].fill(false);
        mask[last[12]..].fill(false);
    } else {
        mask.fill(false)
    }
}
impl Stats {
    fn gap(&mut self, len: usize) {
        self.longest = self.longest.max(len);
        if len >= LONG {
            self.long += len
        }
    }
}
impl<'a> Events<'a> {
    fn record(
        &mut self,
        id: &'a str,
        field: &'static str,
        kind: &'static str,
        step: usize,
        r: Range<usize>,
        s: Stats,
    ) {
        self.id.push(id);
        self.field.push(field);
        self.kind.push(kind);
        self.step.push(step as i32);
        self.start.push((r.start * step) as i32);
        self.stop.push((r.end * step) as i32);
        self.valid.push((s.valid * step) as i32);
        self.longest.push(s.longest as i32);
        self.long.push(s.long as i32);
        self.interval.push(s.pattern[0]);
        self.phase.push(s.pattern[1]);
        self.scheduled.push(s.pattern[2]);
        self.aligned.push(s.pattern[3]);
    }
    fn series(
        &mut self,
        id: &'a str,
        field: &'static str,
        step: usize,
        mask: &[bool],
        months: &[usize],
    ) {
        let Some(first) = mask.iter().position(|&v| v) else {
            self.record(id, field, "series", step, 0..0, Stats::default());
            return;
        };
        let end = mask.iter().rposition(|&v| v).unwrap() + 1;
        let (mut full, mut part) = (Stats::default(), Stats::default());
        let mut i = first;
        let mut start = first;
        while i < end {
            if mask[i] {
                full.valid += 1;
                part.valid += 1;
                i += 1;
                continue;
            }
            let a = i;
            while !mask[i] {
                i += 1;
            }
            let len = (i - a) * step;
            full.gap(len);
            self.record(id, field, "gap", step, a..i, Stats::default());
            if len > BREAK {
                self.record(id, field, "segment", step, start..a, part);
                part = Stats::default();
                start = i;
            } else {
                part.gap(len)
            }
        }
        self.record(id, field, "segment", step, start..end, part);
        self.record(id, field, "series", step, first..end, full);
        let mut n = 0;
        for m in months.windows(2) {
            let a = (m[0] / step).max(first);
            let b = (m[1] / step).min(end);
            if a < b {
                let valid = mask[a..b].iter().filter(|&&x| x).count();
                n += valid;
                self.record(
                    id,
                    field,
                    "month",
                    step,
                    a..b,
                    Stats {
                        valid,
                        pattern: if step == 1 {
                            cadence(&mask[a..b], a, valid)
                        } else {
                            [0; 4]
                        },
                        ..Stats::default()
                    },
                );
            }
        }
        assert_eq!(n, full.valid);
    }
    fn save(self, index: usize) -> Result<()> {
        let mut frame = df!(
            "id"=>self.id,"field"=>self.field,"kind"=>self.kind,"step"=>self.step,
            "a"=>self.start,"b"=>self.stop,"valid"=>self.valid,"longest"=>self.longest,"long_hours"=>self.long,
            "period_h"=>self.interval,"phase"=>self.phase,"scheduled"=>self.scheduled,"aligned"=>self.aligned
        )?;
        ParquetWriter::new(File::create(format!("events/{index:04}.parquet"))?)
            .set_parallel(false)
            .finish(&mut frame)?;
        Ok(())
    }
}

fn calendar() -> (Vec<usize>, Vec<bool>) {
    let epoch = NaiveDate::from_ymd_opt(1980, 1, 1).unwrap();
    let mut months = Vec::new();
    let mut reset = vec![false; H];
    for i in 0..DAYS {
        let d = epoch + chrono::Duration::days(i as i64);
        if d.day() == 1 {
            months.push(i * 24)
        }
        if d.month() == 9 && d.day() == 30 {
            reset[i * 24 + 23] = true;
        }
    }
    months.push(H);
    (months, reset)
}

fn screen<'a>(
    site: &'a Site,
    events: &mut Events<'a>,
    months: &[usize],
    reset: &[bool],
    qc: &mut String,
    alternate: &mut String,
    causes: &mut String,
) -> Result<()> {
    use std::fmt::Write;
    let mut data: Vec<Signal> = (0..CHANNELS.len()).map(|_| Signal::default()).collect();
    load(site, &mut data)?;
    let id = &site.id;
    for (k, s) in data.iter_mut().enumerate() {
        let code = CHANNELS[k].0;
        let outside = s.apply_range(k);
        writeln!(
            qc,
            "{id},{},{code},{},{},{},{},{},{outside}",
            if k < DAILY { "HOURLY" } else { "DAILY" },
            s.rows,
            s.flagged,
            s.nulls,
            s.duplicate,
            s.conflict
        )?;
    }
    let x = |k: usize, i: usize| {
        if k < DAILY && i >= site.hours.end {
            f64::NAN
        } else {
            data[k].get(i)
        }
    };
    let ok = |k: usize, i: usize| x(k, i).is_finite();
    let range = site.hours.start..site.hours.end.min(H);
    let mut mask = vec![false; H];
    macro_rules! hour {
        ($name:expr,$i:ident,$test:expr) => {{
            for $i in range.clone() {
                mask[$i] = $test;
            }
            events.series(id, $name, 1, &mask, months);
        }};
    }
    hour!("temp", t, ok(0, t));
    hour!("gauge", t, ok(1, t));
    hour!("rain_direct", t, ok(2, t + 1));
    hour!(
        "gauge_pair",
        t,
        !reset[t] && (0.0..=6.).contains(&(x(1, t + 1) - x(1, t)))
    );
    hour!("humidity", t, ok(3, t) || ok(4, t + 1));
    hour!("wind_speed", t, ok(5, t + 1));
    hour!(
        "wind_vector",
        t,
        ok(5, t + 1) && (x(5, t + 1) == 0. || ok(6, t + 1))
    );
    hour!("dewpoint", t, ok(7, t));
    hour!("solar", t, ok(8, t + 1) || ok(9, t + 1));
    hour!("swe", t, ok(10, t));
    hour!("snow_depth", t, ok(11, t));
    hour!("temp_99", t, ok(12, t));
    hour!("temp_2", t, ok(13, t));
    hour!("gauge_2", t, ok(14, t));
    hour!("joint", t, ok(0, t) && ok(1, t) && ok(15, t / 24));
    hourly_era(&mut mask, months);
    let before = events.kind.len();
    events.series(id, "hourly_era", 1, &mask, months);
    let mut breakdown = BTreeMap::new();
    for i in before..events.kind.len() {
        if events.kind[i] != "gap" {
            continue;
        }
        let a = events.start[i] as usize;
        let b = events.stop[i] as usize;
        let group = match b - a {
            23 if a % 24 == 1 => "01_to_midnight",
            1..=23 => "other_subday",
            _ => "day_or_more",
        };
        for t in a..b {
            let rain = match x(15, t / 24) {
                0. => "dry",
                v if v > 0. => "wet",
                _ => "unknown",
            };
            let key = (
                group,
                data[0].status(t),
                data[1].status(t),
                data[15].status(t / 24),
                rain,
            );
            *breakdown.entry(key).or_insert(0usize) += 1;
        }
    }
    for ((group, temp, gauge, daily, rain), hours) in breakdown {
        writeln!(causes, "{id},{group},{temp},{gauge},{daily},{rain},{hours}")?;
    }
    // Characterize outages only within shared support. Secondary sensors do
    // not extend a primary series and never change its accepted count.
    let mut day = vec![false; DAYS];
    macro_rules! daily {
        ($name:expr,$i:ident,$test:expr) => {{
            for $i in site.days.clone() {
                day[$i] = $test;
            }
            events.series(id, $name, 24, &day, months);
        }};
    }
    daily!("rain_day", d, ok(15, d));
    daily!("tmin_day", d, ok(16, d));
    daily!("tmax_day", d, ok(17, d));
    daily!("extrema_day", d, x(16, d) <= x(17, d));
    daily!("swe_day", d, ok(18, d));
    daily!("depth_day", d, ok(19, d));
    daily!("rain_day_2", d, ok(20, d));
    for (primary, second, span) in [
        (0, 12, range.clone()),
        (0, 13, range.clone()),
        (1, 14, range),
        (15, 20, site.days.clone()),
    ] {
        let mut covered = 0;
        let mut gaps = 0;
        if let Some(a) = span.clone().find(|&t| ok(primary, t)) {
            let b = span.rev().find(|&t| ok(primary, t)).unwrap();
            for t in a..=b {
                if !ok(primary, t) {
                    gaps += 1;
                    covered += usize::from(ok(second, t))
                }
            }
        }
        writeln!(
            alternate,
            "{id},{},{},{gaps},{covered}",
            if primary == 15 { "DAILY" } else { "HOURLY" },
            CHANNELS[second].0
        )?;
    }
    Ok(())
}

fn roster() -> Result<BTreeMap<String, Site>> {
    let mut roster = BTreeMap::new();
    for row in fs::read_to_string("sites")?.lines() {
        let f: Vec<_> = row.split_whitespace().collect();
        ensure!(f.len() == 5);
        let hours = f[3].parse()?..f[4].parse()?;
        ensure!(hours.start <= hours.end && hours.end <= H + 1);
        let days = f[1].parse()?..f[2].parse()?;
        ensure!(days.start <= days.end && days.end <= DAYS);
        roster.insert(
            f[0].to_owned(),
            Site {
                id: f[0].to_owned(),
                days,
                hours,
                sources: vec![],
            },
        );
    }
    ensure!(roster.len() == 934);
    let inputs = fs::read_to_string("inputs")?;
    ensure!(inputs.lines().count() == 11772);
    for line in inputs.lines() {
        let f: Vec<_> = line.splitn(4, ' ').collect();
        ensure!(f.len() == 4 && matches!(f[1], "DAILY" | "HOURLY"));
        roster
            .get_mut(f[0])
            .context("unknown station")?
            .sources
            .push((f[1] == "DAILY", f[2].to_owned(), f[3].to_owned()));
    }
    Ok(roster)
}
pub fn run() -> Result<()> {
    let sites = roster()?.into_values().collect::<Vec<_>>();
    let (months, reset) = calendar();
    fs::create_dir("events")?;
    fs::create_dir("counts")?;
    fs::create_dir("alternates")?;
    fs::create_dir("causes")?;
    sites
        .par_chunks(12)
        .enumerate()
        .try_for_each(|(index, batch)| -> Result<()> {
            let mut events = Events::default();
            let mut qc = String::new();
            let mut alternate = String::new();
            let mut causes = String::new();
            for site in batch {
                screen(
                    site,
                    &mut events,
                    &months,
                    &reset,
                    &mut qc,
                    &mut alternate,
                    &mut causes,
                )
                .with_context(|| site.id.clone())?;
            }
            fs::write(format!("counts/{index:04}.csv"), qc)?;
            fs::write(format!("alternates/{index:04}.csv"), alternate)?;
            fs::write(format!("causes/{index:04}.csv"), causes)?;
            events.save(index)
        })?;
    println!(
        "screened {} sites with {} workers",
        sites.len(),
        rayon::current_num_threads()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn patterns_and_interior_outages() {
        let x = (1..=672).map(|i| i % 3 == 2).collect::<Vec<_>>();
        assert_eq!(cadence(&x, 1, 224), [3, 2, 224, 224]);
        assert_eq!(cadence(&x[..671], 1, 224), [0; 4]);
        let (m, _) = calendar();
        let mut mask = vec![true; H];
        mask[..m[12]].fill(false);
        mask[m[24]..m[36]].fill(false);
        mask[m[540]..].fill(false);
        mask[0] = true;
        hourly_era(&mut mask, &m);
        assert!(!mask[0] && mask[m[12]] && !mask[m[24]] && mask[m[540] - 1]);
    }
    #[test]
    fn calendar_bounds() {
        let (m, r) = calendar();
        assert_eq!(m.len(), 553);
        assert_eq!(m[2] - m[1], 29 * 24);
        assert_eq!(m[14] - m[13], 28 * 24);
        assert_eq!(m[552], 403248);
        assert_eq!(r.iter().filter(|&&x| x).count(), 46);
        assert!(r[274 * 24 - 1]);
        assert_eq!(
            chrono::DateTime::from_timestamp((EPOCH as i64 + H as i64) * 3600, 0)
                .unwrap()
                .date_naive(),
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()
        );
    }
    #[test]
    fn conflicts_and_flags() {
        let mut x = Signal {
            v: vec![f64::NAN; 2],
            ..Signal::default()
        };
        for (v, q) in [(4., "V"), (4., "E"), (2., "S"), (5., "C"), (4., "V")] {
            x.push(0, Some(v), Some(q))
        }
        assert!(!x.get(0).is_finite() && x.get(1).is_nan());
        assert_eq!((x.flagged, x.duplicate, x.conflict), (1, 1, 1));
    }
    #[test]
    fn no_extrapolation_and_exact_break() {
        for n in [30, 90, 91] {
            let mut out = Events::default();
            let mut x = vec![false; 100];
            x[1] = true;
            x[n + 2] = true;
            out.series("A", "x", 24, &x, &[0, 31 * 24, 100 * 24]);
            let k = out.kind.iter().position(|v| *v == "series").unwrap();
            assert_eq!(
                (out.start[k], out.stop[k], out.valid[k], out.long[k]),
                (24, (n as i32 + 3) * 24, 48, 24 * n as i32)
            );
            assert_eq!(
                out.kind.iter().filter(|&&v| v == "segment").count(),
                if n > 90 { 2 } else { 1 }
            );
        }
        let mut out = Events::default();
        out.series("A", "x", 1, &[false; 10], &[0, 10]);
        assert_eq!(out.kind, ["series"]);
        assert_eq!(out.stop, [0]);
    }
}
