//! Fixed QP1 candidates. Hours are in local clock order and never compacted.
use crate::codec::{Day, expand};
use anyhow::{Result, ensure};
pub const BUDGET: [f64; 7] = [0.1, 0.2, 0.1, 0.05, 0.1, 18000., 0.704];
pub const FIELDS: [&str; 7] = [
    "temp_q8",
    "rh_q8",
    "dew_q8",
    "precip_q8",
    "speed_q8",
    "solar_q8",
    "direction_q8",
];
pub const ARMS: [&str; 4] = [
    "bounded-linear",
    "bounded-root",
    "depression-linear",
    "depression-root",
];
pub type Weather = [[f64; 24]; 7];

#[derive(Clone, Copy)]
pub struct Profile {
    pub depression: bool,
    pub root: bool,
}
impl Profile {
    pub fn parse(name: &str) -> Result<Self> {
        ensure!(ARMS.contains(&name));
        Ok(Self {
            depression: name.starts_with("depression"),
            root: name.ends_with("root"),
        })
    }
}

#[derive(Default)]
pub struct Row {
    pub q: [[u8; 24]; 7],
    pub scale: f32,
    pub exact: Vec<u8>,
}
pub fn sign(x: f64) -> i8 {
    i8::from(x > 0.) - i8::from(x < 0.)
}
fn linear(x: f64, lo: f64, hi: f64) -> u8 {
    if hi == lo {
        0
    } else {
        ((x - lo) * 255. / (hi - lo)).round().clamp(0., 255.) as u8
    }
}
fn pivot(lo: f64, hi: f64) -> Option<u8> {
    if lo > 0. || hi < 0. || hi == lo {
        None
    } else if lo == 0. {
        Some(0)
    } else if hi == 0. {
        Some(255)
    } else {
        Some(linear(0., lo, hi).clamp(1, 254))
    }
}
fn air_code(t: f64, lo: f64, hi: f64) -> u8 {
    match pivot(lo, hi) {
        None => linear(t, lo, hi),
        Some(p) if t < 0. && p > 0 => p - (t * f64::from(p) / lo).round().clamp(1., p as f64) as u8,
        Some(p) if t > 0. && p < 255 => {
            p + (t * f64::from(255 - p) / hi)
                .round()
                .clamp(1., f64::from(255 - p)) as u8
        }
        Some(p) => p,
    }
}
fn air(q: u8, lo: f64, hi: f64) -> f64 {
    match pivot(lo, hi) {
        None => lo + (hi - lo) * f64::from(q) / 255.,
        Some(p) if q < p => lo * f64::from(p - q) / f64::from(p),
        Some(p) if q > p => hi * f64::from(q - p) / f64::from(255 - p),
        Some(_) => 0.,
    }
}
fn dew_range(t: f64, s: &[f64; 8]) -> (f64, f64) {
    (s[4].min(t), s[5].min(t))
}
pub fn peak(x: &[f64; 24]) -> u32 {
    let top = x.iter().copied().fold(0., f64::max);
    if top == 0. {
        return 0;
    }
    x.iter()
        .enumerate()
        .fold(0, |b, (i, &v)| b | ((v == top) as u32) << i)
}
fn mass(q: [u8; 24], total: f64, root: bool) -> [f64; 24] {
    let w = q.map(|v| {
        if root {
            u32::from(v).pow(2)
        } else {
            u32::from(v)
        }
    });
    let sum = w.iter().sum::<u32>();
    if sum == 0 {
        [0.; 24]
    } else {
        w.map(|v| total * f64::from(v) / f64::from(sum))
    }
}
fn positive(x: &[f64; 24]) -> u32 {
    x.iter()
        .enumerate()
        .fold(0, |b, (h, &v)| b | (u32::from(v > 0.) << h))
}
pub fn error(a: f64, b: f64, k: usize) -> f64 {
    let d = (a - b).abs();
    if k == 6 { d.min(360. - d) } else { d }
}
#[derive(Default)]
pub struct Before {
    pub lost_ties: u64,
    pub new_ties: u64,
    pub changed_peak: u64,
    pub rain_max: f64,
    pub solar_max: f64,
    pub inconsistent_days: u64,
    pub over: [u64; 7],
}
impl Row {
    pub fn mask(&self) -> u8 {
        self.exact.first().copied().unwrap_or(0)
    }
    pub fn encode(d: &Day, p: Profile, diag: &mut Before) -> Self {
        let mut row = Self {
            q: d.codes,
            ..Self::default()
        };
        let s = d.stats.map(f64::from);
        let valid = |h: usize| d.masks[0] >> h & 1 == 1;
        let mut depression = [0.0; 24];
        for (h, v) in depression.iter_mut().enumerate() {
            if !valid(h) {
                continue;
            }
            row.q[0][h] = air_code(d.x[0][h], s[0], s[1]);
            let t = air(row.q[0][h], s[0], s[1]);
            if p.depression {
                *v = (t - d.x[2][h]).max(0.)
            } else {
                let (lo, hi) = dew_range(t, &s);
                row.q[2][h] = linear(d.x[2][h], lo, hi);
            }
        }
        if p.depression {
            row.scale = depression.iter().copied().fold(0., f64::max) as f32;
            row.q[2] = depression.map(|v| linear(v, 0., row.scale as f64));
        }
        if p.root {
            for k in [3, 5] {
                let hi = d.x[k].iter().copied().fold(0., f64::max);
                row.q[k] = d.x[k].map(|v| {
                    if v == 0. {
                        0
                    } else {
                        (((v / hi).sqrt() * 255.).round() as u8).max(1)
                    }
                });
            }
        }
        let x = row.approx(d.stats, d.totals, p);
        let (a, b) = (peak(&d.x[3]), peak(&x[3]));
        diag.lost_ties += u64::from(a.count_ones() > 1 && b.count_ones() == 1);
        diag.new_ties += u64::from(a.count_ones() == 1 && b.count_ones() > 1);
        diag.changed_peak += u64::from(a != b);
        let mut mask = if a != b { 8 } else { 0 };
        let mut inconsistent = false;
        for (h, &t) in x[0].iter().enumerate() {
            if !valid(h) {
                continue;
            }
            inconsistent |= d.x[2][h] > d.x[0][h];
            if sign(t) != sign(d.x[0][h]) || x[2][h] > t {
                mask |= 5;
            }
            for k in [0, 2, 3, 4, 5] {
                let e = (x[k][h] - d.x[k][h]).abs();
                if k == 3 {
                    diag.rain_max = diag.rain_max.max(e);
                }
                if k == 5 {
                    diag.solar_max = diag.solar_max.max(e);
                }
                if e > BUDGET[k] || (k >= 3 && (x[k][h] > 0.) != (d.x[k][h] > 0.)) {
                    diag.over[k] += 1;
                    mask |= 1 << k;
                }
            }
        }
        if inconsistent {
            diag.inconsistent_days += 1;
            mask |= 5;
        }
        if mask & 5 != 0 {
            mask |= 5;
            row.scale = 0.;
        }
        if mask != 0 {
            row.exact.push(mask);
            for k in 0..7 {
                if mask >> k & 1 == 0 {
                    continue;
                }
                row.q[k] = [0; 24];
                for v in d.x[k] {
                    row.exact.extend_from_slice(&v.to_le_bytes());
                }
            }
        }
        row
    }
    fn approx(&self, stats: [f32; 8], totals: [f64; 2], p: Profile) -> Weather {
        let mut x = expand(stats, totals, &self.q);
        let s = stats.map(f64::from);
        for (h, &code) in self.q[0].iter().enumerate() {
            let t = air(code, s[0], s[1]);
            x[0][h] = t;
            let q = f64::from(self.q[2][h]);
            x[2][h] = if p.depression {
                t - f64::from(self.scale) * q / 255.
            } else {
                let (lo, hi) = dew_range(t, &s);
                (lo + (hi - lo) * q / 255.).min(hi)
            };
        }
        x[3] = mass(self.q[3], totals[0], p.root);
        x[5] = mass(self.q[5], totals[1] * 1e6, p.root);
        x
    }
    pub fn decode(&self, s: [f32; 8], t: [f64; 2], m: [u32; 4], p: Profile) -> Result<Weather> {
        let tag = self.mask();
        ensure!(tag & !0x3d == 0 && matches!(tag & 5, 0 | 5), "override tag");
        ensure!(
            self.exact.len()
                == if tag == 0 {
                    0
                } else {
                    1 + 192 * tag.count_ones() as usize
                },
            "override length"
        );
        ensure!(
            m[0] > 0 && m[0] <= 0xffffff && m[1..].iter().all(|v| v & !m[0] == 0),
            "mask"
        );
        ensure!(
            s.iter().all(|v| v.is_finite())
                && t.iter().all(|v| v.is_finite() && *v >= 0.)
                && s[0] <= s[1]
                && s[2] >= 0.
                && s[2] <= s[3]
                && s[3] <= 100.
                && s[4] <= s[5]
                && s[6] >= 0.
                && s[6] <= s[7],
            "reference"
        );
        ensure!(
            self.scale.is_finite()
                && self.scale >= 0.
                && ((p.depression && tag & 5 == 0) || self.scale == 0.),
            "depression reference"
        );
        ensure!(s[7] > 0. || self.q[4] == [0; 24], "speed code");
        let mut x = self.approx(s, t, p);
        let mut pos = 1;
        for (k, col) in x.iter_mut().enumerate() {
            let exact = tag >> k & 1 != 0;
            let valid = if k == 6 { m[3] } else { m[0] };
            for (h, v) in col.iter_mut().enumerate() {
                let pad = valid >> h & 1 == 0;
                ensure!(!(exact || pad) || self.q[k][h] == 0, "padding");
                if exact {
                    *v = f64::from_le_bytes(self.exact[pos..pos + 8].try_into()?);
                    pos += 8;
                    ensure!(!pad || v.to_bits() == 0, "exact padding");
                }
                if pad {
                    *v = 0.;
                }
                ensure!(v.is_finite() && (k < 3 || *v >= 0.), "hourly value");
            }
        }
        for (j, k) in [3, 5].into_iter().enumerate() {
            ensure!(positive(&x[k]) == m[j + 1], "positive support");
            if tag >> k & 1 == 0 {
                ensure!(
                    self.q[k].iter().copied().max() == Some(if t[j] == 0. { 0 } else { 255 }),
                    "peak code"
                );
            }
            let sum = x[k].iter().sum::<f64>() / if k == 5 { 1e6 } else { 1. };
            ensure!((sum - t[j]).abs() <= 1e-9, "total");
        }
        Ok(x)
    }
}
