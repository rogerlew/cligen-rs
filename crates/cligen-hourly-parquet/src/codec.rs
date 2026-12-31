use super::{check, Channels, Field, Result};

/// Arrays use Field order. Exact bytes borrow the unannotated Parquet blob.
#[derive(Clone, Debug, Default)]
pub struct EncodedDay<'a> {
    /// valid, wet, lit, bearing
    pub masks: [u32; 4],
    /// air min/max, RH min/max, dew min/max, wind mean/max
    pub stats: [f32; 8],
    /// mm, MJ/m²
    pub totals: [f64; 2],
    pub codes: [[u8; 24]; 7],
    pub exact: &'a [u8],
}

#[derive(Clone, Debug, Default)]
pub struct Samples {
    values: [[f64; 24]; 7],
    valid: u32,
    direction: u32,
    exact: u8,
}
impl Samples {
    pub fn get(&self, field: Field, hour: usize) -> Option<f64> {
        let mask = if field == Field::Direction {
            self.direction
        } else {
            self.valid
        };
        (hour < 24 && mask & (1 << hour) != 0).then(|| self.values[field as usize][hour])
    }
    pub fn exact_mask(&self) -> u8 {
        self.exact
    }
}
fn linear(lo: f64, hi: f64, q: u8) -> f64 {
    lo + (hi - lo) * f64::from(q) / 255.
}
fn air(lo: f64, hi: f64, q: u8) -> f64 {
    if lo == hi || lo > 0. || hi < 0. {
        return linear(lo, hi, q);
    }
    let p = if lo == 0. {
        0
    } else if hi == 0. {
        255
    } else {
        (-lo * 255. / (hi - lo)).round().clamp(1., 254.) as u8
    };
    match q.cmp(&p) {
        std::cmp::Ordering::Equal => 0.,
        std::cmp::Ordering::Less => lo * f64::from(p - q) / f64::from(p),
        std::cmp::Ordering::Greater => hi * f64::from(q - p) / f64::from(255 - p),
    }
}
fn tag(bytes: &[u8]) -> Result<u8> {
    let Some(&t) = bytes.first() else {
        return Ok(0);
    };
    check(
        t != 0 && t & !0x3d == 0 && matches!(t & 5, 0 | 5),
        "exact_hours",
        "override tag",
    )?;
    check(
        bytes.len() == 1 + 192 * t.count_ones() as usize,
        "exact_hours",
        "override length",
    )?;
    Ok(t)
}
impl EncodedDay<'_> {
    /// On error discard the output. A successful decode replaces all samples.
    pub fn decode_into(&self, out: &mut Samples) -> Result<()> {
        self.decode(Channels::ALL, out)
    }
    pub(crate) fn references(&self) -> Result<()> {
        let [valid, wet, lit, dir] = self.masks;
        check(
            (1..=0xffffff).contains(&valid) && (wet | lit | dir) & !valid == 0,
            "valid_hours",
            "mask",
        )?;
        let run = valid >> valid.trailing_zeros();
        check(run & (run + 1) == 0, "valid_hours", "discontinuous mask")?;
        let s = self.stats;
        check(
            s.iter().all(|v| v.is_finite())
                && self.totals.iter().all(|&v| v.is_finite() && v >= 0.),
            "daily",
            "reference",
        )?;
        check(s[0] <= s[1] && s[4] <= s[5], "temperature", "reference")?;
        check(
            0. <= s[2] && s[2] <= s[3] && s[3] <= 100.,
            "rh_pct",
            "reference",
        )?;
        check(0. <= s[6] && s[6] <= s[7], "wind_max_ms", "reference")
    }
    pub(crate) fn decode(&self, channels: Channels, out: &mut Samples) -> Result<()> {
        self.references()?;
        let bits = tag(self.exact)?;
        out.valid = self.masks[0];
        out.direction = self.masks[3];
        out.exact = bits;
        for field in Field::ALL {
            if !channels.dependencies().has(field) {
                continue;
            }
            let k = field as usize;
            let codes = &self.codes[k];
            let mask = if k == 6 { out.direction } else { out.valid };
            let exact = bits & field.bit() != 0;
            padding(field, codes, mask, exact)?;
            if exact {
                let offset = 1 + 192 * (bits & (field.bit() - 1)).count_ones() as usize;
                unpack(
                    field,
                    &self.exact[offset..offset + 192],
                    mask,
                    &mut out.values[k],
                )?;
                self.exact_stats(field, mask, &out.values[k])?;
            } else {
                self.approx(field, out)?;
            }
            if let Some(j) = mass_index(field) {
                self.closure(field, j, &out.values[k])?
            }
        }
        Ok(())
    }
    fn exact_stats(&self, field: Field, mask: u32, x: &[f64; 24]) -> Result<()> {
        let i = match field {
            Field::Air => 0,
            Field::Dew => 4,
            Field::Speed => 6,
            _ => return Ok(()),
        };
        let valid = x
            .iter()
            .enumerate()
            .filter_map(|(h, &v)| (mask & (1 << h) != 0).then_some(v));
        let high = valid.clone().fold(f64::NEG_INFINITY, f64::max);
        let first = if field == Field::Speed {
            valid.sum::<f64>() / f64::from(mask.count_ones())
        } else {
            valid.fold(f64::INFINITY, f64::min)
        };
        check(
            [first as f32, high as f32] == self.stats[i..i + 2],
            field.column(),
            "exact references",
        )
    }
    fn approx(&self, field: Field, out: &mut Samples) -> Result<()> {
        let k = field as usize;
        let q = &self.codes[k];
        let s = self.stats.map(f64::from);
        if let Some(j) = mass_index(field) {
            let total = self.totals[j] * [1., 1e6][j];
            check(
                q.iter().copied().max() == Some(if total > 0. { 255 } else { 0 }),
                field.column(),
                "peak code",
            )?;
            let sum = q.iter().map(|&v| u32::from(v)).sum::<u32>().max(1);
            out.values[k] = q.map(|v| total * f64::from(v) / f64::from(sum));
            return Ok(());
        }
        if field == Field::Speed {
            check(s[7] > 0. || *q == [0; 24], field.column(), "speed code")?;
        }
        for (h, &code) in q.iter().enumerate() {
            let v = f64::from(code);
            out.values[k][h] = match field {
                Field::Air => air(s[0], s[1], code),
                Field::Dew => {
                    let t = out.values[0][h];
                    let hi = t.min(s[5]);
                    linear(t.min(s[4]), hi, code).min(hi)
                }
                Field::Humidity => 100. * v / 255.,
                Field::Speed => s[7] * v / 255.,
                Field::Direction => 360. * v / 256.,
                _ => unreachable!(),
            };
        }
        Ok(())
    }
    fn closure(&self, field: Field, j: usize, col: &[f64; 24]) -> Result<()> {
        let mut mask = 0;
        for (h, &v) in col.iter().enumerate() {
            if v > 0. {
                mask |= 1 << h
            }
        }
        check(
            mask == self.masks[1 + j] && (mask != 0) == (self.totals[j] > 0.),
            field.column(),
            "positive support",
        )?;
        let sum = col.iter().sum::<f64>() / [1., 1e6][j];
        check(
            (sum - self.totals[j]).abs() <= 1e-9,
            field.column(),
            "total",
        )
    }
}
fn mass_index(field: Field) -> Option<usize> {
    match field {
        Field::Precip => Some(0),
        Field::Solar => Some(1),
        _ => None,
    }
}
fn padding(field: Field, codes: &[u8; 24], mask: u32, exact: bool) -> Result<()> {
    for (h, &q) in codes.iter().enumerate() {
        check(
            q == 0 || (!exact && mask & (1 << h) != 0),
            field.column(),
            "padding",
        )?;
    }
    Ok(())
}
fn unpack(field: Field, bytes: &[u8], mask: u32, values: &mut [f64; 24]) -> Result<()> {
    for (h, chunk) in bytes.chunks_exact(8).enumerate() {
        let v = f64::from_le_bytes(chunk.try_into().unwrap());
        check(
            mask & (1 << h) != 0 || v.to_bits() == 0,
            field.column(),
            "exact padding",
        )?;
        check(
            v.is_finite() && ((field as usize) < 3 || v >= 0.),
            field.column(),
            "hourly value",
        )?;
        values[h] = v;
    }
    Ok(())
}
