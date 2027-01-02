//! QP0 research projection. All integrals and quantizer arithmetic use f64.
use anyhow::{Result, ensure};
use arrow_array::{
    builder::{Float64Builder, ListBuilder, UInt8Builder},
    *,
};
use std::sync::Arc;

pub const NAMES: [&str; 7] = [
    "temp_c",
    "rh_pct",
    "dew_c",
    "precip_mm",
    "wind_ms",
    "solar_j_m2",
    "wind_deg",
];
pub const MODES: [&str; 4] = ["list", "fixed", "binary", "exact"];
pub const FLAGS: [&str; 7] = [
    "raw_mask",
    "fill_mask",
    "outside_mask",
    "review_mask",
    "rain_ingest",
    "rain_control",
    "rain_method",
];
pub const GRADES: [&str; 7] = [
    "temp_grade",
    "rh_grade",
    "dew_grade",
    "rain_grade",
    "speed_grade",
    "solar_grade",
    "bearing_grade",
];
pub const MASK: [&str; 4] = ["valid_hours", "wet_hours", "lit_hours", "direction_hours"];
pub const STATS: [&str; 8] = [
    "tmin_c",
    "tmax_c",
    "rhmin_pct",
    "rhmax_pct",
    "dewmin_c",
    "dewmax_c",
    "wind_mean_ms",
    "wind_max_ms",
];

pub fn get<'a, T: 'static>(b: &'a RecordBatch, k: &str) -> &'a T {
    b.column_by_name(k)
        .unwrap()
        .as_any()
        .downcast_ref()
        .unwrap()
}
#[derive(Default, Clone)]
pub struct Day {
    pub date: i32,
    pub masks: [u32; 4],
    pub flags: [[u8; 24]; 7],
    pub grades: [[u8; 24]; 2],
    pub x: [[f64; 24]; 7],
    pub codes: [[u8; 24]; 7],
    pub stats: [f32; 8],
    pub totals: [f64; 2],
}
fn linear(v: f64, lo: f64, hi: f64) -> u8 {
    if hi == lo {
        0
    } else {
        ((v - lo) * 255.0 / (hi - lo)).round().clamp(0., 255.) as u8
    }
}
fn positive(v: f64, hi: f64) -> u8 {
    if v > 0. { linear(v, 0., hi).max(1) } else { 0 }
}
impl Day {
    pub fn encode(&mut self) {
        let mut lo = [f64::INFINITY; 7];
        let mut hi = [f64::NEG_INFINITY; 7];
        let mut speed = 0.;
        for h in 0..24 {
            if self.masks[0] >> h & 1 == 0 {
                continue;
            }
            for k in 0..7 {
                lo[k] = lo[k].min(self.x[k][h]);
                hi[k] = hi[k].max(self.x[k][h]);
            }
            speed += self.x[4][h];
            for (j, k) in [3, 5].into_iter().enumerate() {
                self.totals[j] += self.x[k][h];
                self.masks[j + 1] |= u32::from(self.x[k][h] > 0.) << h;
            }
        }
        self.totals[1] /= 1e6;
        self.stats = [
            lo[0],
            hi[0],
            lo[1],
            hi[1],
            lo[2],
            hi[2],
            speed / self.masks[0].count_ones() as f64,
            hi[4],
        ]
        .map(|v| v as f32);
        for h in 0..24 {
            if self.masks[0] >> h & 1 == 0 {
                continue;
            }
            for k in [0, 2] {
                self.codes[k][h] = linear(self.x[k][h], lo[k], hi[k]);
            }
            self.codes[1][h] = linear(self.x[1][h], 0., 100.);
            for k in [3, 4, 5] {
                self.codes[k][h] = positive(self.x[k][h], hi[k]);
            }
            self.codes[6][h] = ((self.x[6][h] * 256. / 360.).round() as u16 % 256) as u8;
        }
    }
    fn sparse(&self, k: usize) -> Vec<u8> {
        let mask = self.masks[if k == 3 { 1 } else { 2 }];
        (0..24)
            .filter(|i| mask >> i & 1 == 1)
            .map(|i| self.codes[k][i])
            .collect()
    }
}
pub fn expand(s: [f32; 8], t: [f64; 2], q: &[[u8; 24]; 7]) -> [[f64; 24]; 7] {
    let s = s.map(f64::from);
    let mut x = [[0.; 24]; 7];
    for k in [3, 5] {
        let sum: u32 = q[k].iter().map(|&c| u32::from(c)).sum();
        if sum != 0 {
            let total = if k == 3 { t[0] } else { t[1] * 1e6 };
            x[k] = q[k].map(|c| total * f64::from(c) / f64::from(sum));
        }
    }
    for (k, min, max) in [
        (0, s[0], s[1]),
        (1, 0., 100.),
        (2, s[4], s[5]),
        (4, 0., s[7]),
    ] {
        x[k] = q[k].map(|c| min + (max - min) * f64::from(c) / 255.);
    }
    x[6] = q[6].map(|c| 360. * f64::from(c) / 256.);
    x
}
pub fn payload(days: &[Day], k: usize, mode: &str) -> ArrayRef {
    let sparse = k == 3 || k == 5;
    match mode {
        "exact" => {
            let mut b = ListBuilder::new(Float64Builder::with_capacity(days.len() * 24));
            for d in days {
                b.values().append_slice(&d.x[k]);
                b.append(true);
            }
            Arc::new(b.finish())
        }
        "fixed" => {
            Arc::new(FixedSizeBinaryArray::try_from_iter(days.iter().map(|d| d.codes[k])).unwrap())
        }
        "binary" => {
            if sparse {
                Arc::new(BinaryArray::from_iter_values(
                    days.iter().map(|d| d.sparse(k)),
                ))
            } else {
                Arc::new(BinaryArray::from_iter_values(
                    days.iter().map(|d| d.codes[k]),
                ))
            }
        }
        "list" => {
            let mut b = ListBuilder::new(UInt8Builder::with_capacity(days.len() * 24));
            for d in days {
                if sparse {
                    b.values().append_slice(&d.sparse(k));
                } else {
                    b.values().append_slice(&d.codes[k]);
                }
                b.append(true);
            }
            Arc::new(b.finish())
        }
        _ => unreachable!(),
    }
}
fn list<'a, T: arrow_array::types::ArrowPrimitiveType>(
    b: &'a RecordBatch,
    k: &str,
    i: usize,
) -> &'a [T::Native] {
    let a = get::<ListArray>(b, k);
    let v = a
        .values()
        .as_any()
        .downcast_ref::<PrimitiveArray<T>>()
        .unwrap();
    let offsets = a.value_offsets();
    &v.values()[offsets[i] as usize..offsets[i + 1] as usize]
}
pub fn unpack(batch: &RecordBatch, i: usize, mode: &str) -> Result<[[f64; 24]; 7]> {
    use arrow_array::types::*;
    if mode == "exact" {
        return Ok(std::array::from_fn(|k| {
            list::<Float64Type>(batch, NAMES[k], i).try_into().unwrap()
        }));
    }
    let mut q = [[0; 24]; 7];
    for (k, key) in NAMES.iter().enumerate() {
        let v = match mode {
            "list" => list::<UInt8Type>(batch, key, i),
            "fixed" => get::<FixedSizeBinaryArray>(batch, key).value(i),
            "binary" => get::<BinaryArray>(batch, key).value(i),
            _ => unreachable!(),
        };
        if (k == 3 || k == 5) && mode != "fixed" {
            let mask =
                get::<UInt32Array>(batch, if k == 3 { "wet_hours" } else { "lit_hours" }).value(i);
            ensure!(v.len() == mask.count_ones() as usize);
            let mut j = 0;
            for (h, code) in q[k].iter_mut().enumerate() {
                if mask >> h & 1 == 1 {
                    *code = v[j];
                    j += 1;
                }
            }
        } else {
            q[k].copy_from_slice(v);
        }
    }
    let s = STATS.map(|key| get::<Float32Array>(batch, key).value(i));
    let t = ["precip_total_mm", "solar_mj_m2"].map(|key| get::<Float64Array>(batch, key).value(i));
    Ok(expand(s, t, &q))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wet_and_constant() {
        let mut d = Day::default();
        d.masks[0] = 0xffffff;
        d.x[0] = [-3.; 24];
        d.x[3][9] = 1.;
        d.x[3][10] = 2.;
        d.x[3][13] = 4.;
        d.x[6][0] = 360.;
        d.encode();
        assert_eq!(d.masks[1], 0x2600);
        assert_eq!(d.sparse(3), [64, 128, 255]);
        assert_eq!(d.codes[6][0], 0);
        let x = expand(d.stats, d.totals, &d.codes);
        assert_eq!(x[0], [-3.; 24]);
        assert_eq!(x[3].iter().sum::<f64>(), 7.);
        assert_eq!(x[5], [0.; 24]);
    }
}
