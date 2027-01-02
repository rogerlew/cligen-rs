//! Q1. Count evidence on the actual contributing days of each estimator.
//! Each station is independent. Assemble partitions by explicit local indices.
mod bundle;
use anyhow::{Context, Result, ensure};
use chrono::{Datelike, Days, NaiveDate};
use polars_core::prelude::*;
use polars_io::prelude::*;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::BufWriter,
};

#[derive(Deserialize)]
struct Site {
    network: String,
    station: String,
    site: usize,
    n: usize,
    lo: usize,
    latitude: f64,
    longitude: f64,
    offset_hours: i32,
}

#[derive(Default, Copy, Clone)]
struct Day {
    eligible: bool,
    wet: bool,
    qmin: i32,
    qmax: i32,
    qrain: i32,
    rejected: bool,
    uniform_day: bool,
}
#[derive(Default, Copy, Clone)]
struct Hour {
    fill: i32,
    ext: i32,
    review: i32,
    raw: i32,
    grades: i32,
    extra: i32,
    solar: i32,
    rain: f64,
}

fn read<T: Copy + Default>(
    name: &str,
    s: &Site,
    len: usize,
    key: &str,
    base: usize,
    decode: impl Fn(&DataFrame) -> Result<Vec<T>>,
) -> Result<Vec<T>> {
    let mut out = vec![T::default(); len];
    let mut seen = vec![false; len];
    for entry in fs::read_dir(format!("{name}/site={}", s.site))? {
        let df = ParquetReader::new(File::open(entry?.path())?)
            .read_parallel(ParallelStrategy::None)
            .set_rechunk(true)
            .finish()?;
        ensure!(df.columns().iter().all(|c| c.null_count() == 0));
        let keys = df.column(key)?.i32()?;
        for (i, row) in keys.into_no_null_iter().zip(decode(&df)?) {
            let j = (i as usize).checked_sub(base).context("before span")?;
            ensure!(j < len && !seen[j], "out-of-bounds or duplicate key");
            seen[j] = true;
            out[j] = row;
        }
    }
    ensure!(seen.into_iter().all(|v| v), "missing index");
    Ok(out)
}

fn hours(f: &DataFrame) -> Result<Vec<Hour>> {
    let col = |name: &str| -> Result<&[i32]> { Ok(f.column(name)?.i32()?.cont_slice()?) };
    let (fill, ext, review, raw, grades, extra, solar) = (
        col("fill")?,
        col("ext")?,
        col("review")?,
        col("raw_mask")?,
        col("grades")?,
        col("extra")?,
        col("solar")?,
    );
    let rain = f.column("precip_mm")?.f64()?.cont_slice()?;
    Ok((0..f.height())
        .map(|i| Hour {
            fill: fill[i],
            ext: ext[i],
            review: review[i],
            raw: raw[i],
            grades: grades[i],
            extra: extra[i],
            solar: solar[i],
            rain: rain[i],
        })
        .collect())
}
fn days(f: &DataFrame) -> Result<Vec<Day>> {
    let mut rows = Vec::with_capacity(f.height());
    for i in 0..f.height() {
        let int = |k: &str| -> Result<i32> { f.column(k)?.i32()?.get(i).context("integer") };
        let flag = |k: &str| -> Result<bool> { f.column(k)?.bool()?.get(i).context("flag") };
        rows.push(Day {
            eligible: flag("eligible")?,
            wet: flag("wet")?,
            qmin: int("qmin")?,
            qmax: int("qmax")?,
            qrain: int("qrain")?,
            rejected: flag("rejected")?,
            uniform_day: flag("uniform_day")?,
        });
    }
    Ok(rows)
}

#[derive(Default, Serialize)]
struct Evidence {
    years: i32,
    dates: i32,
    wet_dates: i32,
    hours: i32,
    raw: i32,
    unmarked: i32,
    filled: i32,
    outside: i32,
    reviewed: i32,
    unchanged_days: i32,
    raw_days: i32,
    longest_fill: i32,
    estimated: i32,
    corrected: i32,
    verified: i32,
    derived: i32,
    paired: i32,
    calm: i32,
    bearings: i32,
    bearing_grades: [i32; 4],
    daylight: i32,
    daylight_unmarked: i32,
    daylight_filled: i32,
    daylight_outside: i32,
    solar_routes: [i32; 6],
    adjusted: i32,
    uniform_days: i32,
    rejected: i32,
    qmin: [i32; 4],
    qmax: [i32; 4],
    qrain: [i32; 4],
    peak_months: i32,
    wet_peak_months: i32,
    unmarked_wet_peaks: i32,
    #[serde(skip)]
    year: i32,
    #[serde(skip)]
    run: i32,
    #[serde(skip)]
    next: usize,
    #[serde(skip)]
    best: f64,
    #[serde(skip)]
    best_unmarked: bool,
}

impl Evidence {
    fn add(&mut self, group: usize, d: Day, hs: &[Hour], light: &[bool], start: usize, year: i32) {
        let channel = if group >= 6 { 3 } else { group };
        let peak = group == 9;
        let bit = 1 << channel;
        let clean = self.unmarked;
        let raw = self.raw;
        if self.year != year {
            self.years += 1;
            self.year = year;
            if peak {
                self.peak_months += 1;
                self.best = 0.;
                self.best_unmarked = false;
            }
        }
        if self.next != start {
            self.run = 0;
        }
        self.next = start + hs.len();
        self.dates += 1;
        self.wet_dates += i32::from(d.wet);
        self.qmin[d.qmin as usize] += 1;
        self.qmax[d.qmax as usize] += 1;
        self.qrain[if d.rejected { 0 } else { d.qrain as usize }] += 1;
        self.rejected += i32::from(d.rejected);
        self.uniform_days += i32::from(d.uniform_day);
        self.hours += hs.len() as i32;
        for (i, h) in hs.iter().enumerate() {
            let fill = h.fill & bit != 0;
            let outside = h.ext & bit != 0;
            let retained = !fill && !outside;
            self.raw += i32::from(h.raw & bit != 0);
            self.unmarked += i32::from(retained);
            self.filled += i32::from(fill);
            self.outside += i32::from(outside);
            self.reviewed += i32::from(h.review & bit != 0);
            self.run = if fill { self.run + 1 } else { 0 };
            self.longest_fill = self.longest_fill.max(self.run);
            match (h.grades >> (2 * channel)) & 3 {
                1 => self.estimated += 1,
                2 => self.corrected += 1,
                3 => self.verified += 1,
                _ => (),
            }
            match channel {
                0..=2 => {
                    self.derived += i32::from(
                        !retained
                            && h.extra & 8 != 0
                            && (channel != 0 || (h.fill | h.ext) & 6 == 0),
                    )
                }
                3 => {
                    self.adjusted += i32::from(h.extra & 16 != 0);
                    // First tied maximum wins. Dry months count as support but have no storm.
                    if peak && h.rain > self.best {
                        self.wet_peak_months += i32::from(self.best == 0.);
                        self.unmarked_wet_peaks +=
                            i32::from(retained) - i32::from(self.best_unmarked);
                        self.best = h.rain;
                        self.best_unmarked = retained;
                    }
                }
                4 => {
                    self.paired += h.extra & 1;
                    self.calm += i32::from(h.extra & 2 != 0);
                    self.bearings += i32::from(h.extra & 32 != 0);
                    self.bearing_grades[((h.grades >> 12) & 3) as usize] += 1;
                }
                5 => {
                    self.solar_routes[h.solar as usize] += 1;
                    if light[i] {
                        self.daylight += 1;
                        self.daylight_unmarked += i32::from(retained);
                        self.daylight_filled += i32::from(fill);
                        self.daylight_outside += i32::from(outside);
                    }
                }
                _ => unreachable!(),
            }
        }
        self.unchanged_days += i32::from(self.unmarked - clean == 24);
        self.raw_days += i32::from(self.raw - raw == 24);
    }
}

const GROUPS: [&str; 10] = [
    "air", "rh", "dew", "rain", "wind", "solar", "wet", "prev_wet", "prev_dry", "peak",
];

// Seasonal declination as in crates/cligen/src/daily.rs, solar_rmx.
// Approximate midpoint elevation sign using mean solar time and a flat horizon.
fn daylight_limit(latitude: f64, ordinal: u32) -> f64 {
    let phase = std::f64::consts::TAU * (ordinal as f64 - 80.25) / 365.25;
    -latitude.to_radians().tan() * (0.4102 * phase.sin()).tan()
}

fn station(s: &Site) -> Result<Vec<[Evidence; 10]>> {
    let hs = read("hours", s, s.n, "i", 0, hours)?;
    let base = s.lo / 24;
    let ds = read("days", s, (s.lo + s.n).div_ceil(24) - base, "d", base, days)?;
    let mut out: Vec<[Evidence; 10]> = (0..12).map(|_| Default::default()).collect();
    let epoch = NaiveDate::from_ymd_opt(1980, 1, 1).unwrap();
    let angle: [f64; 24] = std::array::from_fn(|h| {
        ((h as f64 + 0.5 - f64::from(s.offset_hours) - 12.) * 15. + s.longitude)
            .to_radians()
            .cos()
    });
    for (j, &d) in ds.iter().enumerate() {
        let day = base + j;
        let start = (day * 24).saturating_sub(s.lo);
        let stop = ((day + 1) * 24 - s.lo).min(s.n);
        ensure!(d.eligible == (stop - start == 24));
        if !d.eligible {
            continue;
        }
        let date = epoch + Days::new(day as u64);
        let year = date.year();
        let m = date.month0() as usize;
        let e = &mut out[m];
        let x = &hs[start..stop];
        let limit = daylight_limit(s.latitude, date.ordinal());
        let light: [bool; 24] = std::array::from_fn(|h| {
            if s.network == "GHCN" {
                angle[h] > limit
            } else {
                x[h].extra & 4 != 0
            }
        });
        let month_begin = day - date.day0() as usize;
        let month_end = month_begin
            + (date
                .with_day(1)
                .unwrap()
                .checked_add_months(chrono::Months::new(1))
                .unwrap()
                - date.with_day(1).unwrap())
            .num_days() as usize;
        let full = month_begin * 24 >= s.lo && month_end * 24 <= s.lo + s.n;
        let prev = j.checked_sub(1).map(|i| ds[i]).filter(|v| v.eligible);
        for (k, b) in e.iter_mut().enumerate() {
            let eligible = match k {
                6 => d.wet,
                7 => prev.is_some_and(|p| p.wet),
                8 => prev.is_some_and(|p| !p.wet),
                9 => full,
                _ => true,
            };
            if eligible {
                b.add(k, d, x, &light, start, year);
            }
        }
    }
    Ok(out)
}

fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("verify") => return bundle::verify(),
        Some("manifest") => return bundle::publish(),
        None => (),
        _ => anyhow::bail!("expected verify, manifest, or no arguments"),
    }
    let sites: Vec<Site> = serde_json::from_reader(File::open("sites.json")?)?;
    ensure!(sites.len() == 1729);
    let result = sites.par_iter().map(station).collect::<Result<Vec<_>>>()?;
    let mut w = BufWriter::new(File::create("samples.ndjson")?);
    for (s, months) in sites.iter().zip(result) {
        for (m, groups) in months.into_iter().enumerate() {
            for (family, counts) in GROUPS.iter().zip(groups) {
                serde_json::to_writer(
                    &mut w,
                    &serde_json::json!({"network":s.network,"station":s.station,"month":m+1,"family":family,"counts":counts}),
                )?;
                std::io::Write::write_all(&mut w, b"\n")?;
            }
        }
    }
    std::io::Write::flush(&mut w)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_and_partial_membership() {
        let mut e = Evidence::default();
        let mut x = [Hour {
            fill: 8,
            ..Hour::default()
        }; 24];
        let day = Day::default();
        e.add(3, day, &x, &[false; 24], 0, 2000);
        x[3] = Hour {
            ext: 8,
            ..Hour::default()
        };
        e.add(3, day, &x, &[false; 24], 24, 2000);
        e.add(3, day, &x, &[false; 24], 96, 2000);
        assert_eq!(
            (e.longest_fill, e.filled, e.outside, e.unmarked),
            (27, 70, 2, 0)
        );
        assert_eq!((e.years, e.raw_days), (1, 0));
    }

    #[test]
    fn peak_attribution() {
        let mut e = Evidence::default();
        let mut x = [Hour::default(); 24];
        x[0].rain = 2.;
        x[1] = Hour {
            rain: 2.,
            fill: 8,
            raw: 8,
            extra: 16,
            ..Hour::default()
        };
        e.add(9, Day::default(), &x, &[false; 24], 0, 2023);
        assert_eq!((e.unmarked_wet_peaks, e.adjusted, e.raw), (1, 1, 1));
        x[1].rain = 3.;
        e.add(9, Day::default(), &x, &[false; 24], 24, 2023);
        e.add(
            9,
            Day::default(),
            &[Hour::default(); 24],
            &[false; 24],
            8784,
            2024,
        );
        assert_eq!(
            (e.peak_months, e.wet_peak_months, e.unmarked_wet_peaks),
            (2, 1, 0)
        );
    }

    #[test]
    fn polar_midpoints() {
        assert!(daylight_limit(71., 172) < -1.);
        assert!(daylight_limit(71., 355) > 1.);
    }
}
