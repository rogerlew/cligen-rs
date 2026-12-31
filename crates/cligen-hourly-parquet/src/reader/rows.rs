use super::*;
use arrow_schema::DataType::*;
pub(super) const MASKS: [&str; 4] = ["valid_hours", "wet_hours", "lit_hours", "direction_hours"];
const STATS: [&str; 8] = [
    "tmin_c",
    "tmax_c",
    "rhmin_pct",
    "rhmax_pct",
    "dewmin_c",
    "dewmax_c",
    "wind_mean_ms",
    "wind_max_ms",
];
const TOTALS: [&str; 2] = ["precip_total_mm", "solar_mj_m2"];
const FLAGS: [&str; 9] = [
    "raw_mask",
    "fill_mask",
    "outside_mask",
    "review_mask",
    "grades_lo",
    "grades_hi",
    "rain_ingest",
    "rain_control",
    "rain_method",
];
const CTRL: [&str; 9] = [
    "reported_tmin_c",
    "reported_tmax_c",
    "reported_precip_mm",
    "tmin_grade",
    "tmax_grade",
    "precip_grade",
    "pulse_rejected",
    "timing_review",
    "porter_action",
];
const PAIRS: [Field; 4] = [Field::Air, Field::Humidity, Field::Dew, Field::Speed];
const EXTRA: [Field; 3] = [Field::Precip, Field::Solar, Field::Direction];
pub(super) fn schema(a: &ArrowReaderMetadata) -> Result<()> {
    let s = a.schema();
    let mut names = std::collections::HashSet::new();
    for f in s.fields() {
        check(
            names.insert(f.name()) && !f.data_type().is_nested(),
            "schema",
            "duplicate or nested",
        )?;
    }
    let require = |key: &'static str, t, nullable| {
        let f = s.field_with_name(key).map_err(format)?;
        check(
            *f.data_type() == t && f.is_nullable() == nullable,
            key,
            "type or nullability",
        )
    };
    require("date", Date32, false)?;
    for k in ["network", "station"] {
        require(k, Utf8, false)?
    }
    for k in MASKS {
        require(k, UInt32, false)?
    }
    for k in STATS {
        require(k, Float32, false)?
    }
    for k in TOTALS {
        require(k, Float64, false)?
    }
    for k in FLAGS.into_iter().chain(Field::ALL.map(Field::column)) {
        require(k, FixedSizeBinary(24), false)?
    }
    require("exact_hours", Binary, false)?;
    for (k, t) in CTRL.into_iter().zip([
        Float64, Float64, Float64, Int32, Int32, Int32, Boolean, Boolean, Utf8,
    ]) {
        require(k, t, true)?
    }
    Ok(())
}
pub(super) fn columns(q: Query) -> Vec<&'static str> {
    let mut v = vec!["network", "station", "date", "valid_hours"];
    let fields = if q.hourly {
        q.fields.dependencies()
    } else {
        q.fields
    };
    for (i, f) in PAIRS.into_iter().enumerate() {
        if fields.has(f) {
            v.extend_from_slice(&STATS[2 * i..2 * i + 2])
        }
    }
    for (i, f) in EXTRA.into_iter().enumerate() {
        if fields.has(f) {
            v.push(MASKS[i + 1]);
            if i < 2 {
                v.push(TOTALS[i])
            }
        }
    }
    if q.hourly {
        for f in Field::ALL {
            if fields.has(f) {
                v.push(f.column())
            }
        }
        if fields.0 & 0x3d != 0 || q.quality == Quality::Include {
            v.push("exact_hours")
        }
    }
    if q.quality == Quality::Include {
        v.extend(CTRL);
        if q.hourly {
            v.extend(FLAGS)
        }
    }
    v
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Controls {
    pub reported_tmin_c: Option<f64>,
    pub reported_tmax_c: Option<f64>,
    pub reported_precip_mm: Option<f64>,
    pub tmin_grade: Option<i32>,
    pub tmax_grade: Option<i32>,
    pub precip_grade: Option<i32>,
    pub pulse_rejected: Option<bool>,
    pub timing_review: Option<bool>,
    pub porter_action: Option<String>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub raw_mask: u8,
    pub fill_mask: u8,
    pub outside_mask: u8,
    pub review_mask: u8,
    pub grades_lo: u8,
    pub grades_hi: u8,
    pub rain_ingest: u8,
    pub rain_control: u8,
    pub rain_method: u8,
}
impl Flags {
    pub fn grade(self, f: Field) -> u8 {
        let i = f as usize;
        (if i < 4 {
            self.grades_lo
        } else {
            self.grades_hi
        } >> (2 * (i % 4)))
            & 3
    }
    fn validate(self, snow: bool) -> Result<()> {
        check(
            self.raw_mask < 128 && (self.fill_mask | self.outside_mask | self.review_mask) < 64,
            "flags",
            "reserved bit",
        )?;
        check(
            self.fill_mask & self.outside_mask == 0,
            "fill_mask",
            "overlap",
        )?;
        check(
            self.grades_hi < 64 && (snow || self.grades_lo | self.grades_hi == 0),
            "grades",
            "network or reserved bit",
        )?;
        check(
            self.rain_ingest <= 7 && self.rain_control <= 2,
            "rain_ingest",
            "code",
        )?;
        check(
            !snow || self.rain_ingest | self.rain_control == 0,
            "rain_control",
            "network",
        )?;
        check(
            self.rain_method == 0 || (snow && (7..=11).contains(&self.rain_method)),
            "rain_method",
            "code",
        )
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Daily {
    pub date: i32,
    pub valid_hours: u32,
    pub wet_hours: Option<u32>,
    pub lit_hours: Option<u32>,
    pub direction_hours: Option<u32>,
    pub precip_total_mm: Option<f64>,
    pub solar_mj_m2: Option<f64>,
    pub temp_min_max_c: Option<[f32; 2]>,
    pub rh_min_max_pct: Option<[f32; 2]>,
    pub dew_min_max_c: Option<[f32; 2]>,
    pub wind_mean_max_ms: Option<[f32; 2]>,
    pub controls: Option<Controls>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Hour {
    pub utc_hour: i64,
    pub date: i32,
    pub local_hour: u8,
    pub valid_hours: u32,
    pub temp_c: Option<f64>,
    pub rh_pct: Option<f64>,
    pub dew_c: Option<f64>,
    pub precip_mm: Option<f64>,
    pub wind_ms: Option<f64>,
    pub solar_j_m2: Option<f64>,
    pub wind_deg: Option<f64>,
    /// Bits for requested fields only. Quantization is independent of origin.
    pub exact_mask: u8,
    pub flags: Option<Flags>,
    pub controls: Option<std::sync::Arc<Controls>>,
}
pub(super) struct Row<'a> {
    pub b: &'a RecordBatch,
    pub i: usize,
    pub date: i32,
    pub st: &'a Station,
}
impl<'a> Row<'a> {
    fn col<T: 'static>(&self, k: &str) -> Option<&'a T> {
        self.b.column_by_name(k)?.as_any().downcast_ref()
    }
    fn required<T: 'static>(&self, k: &'static str) -> Result<&'a T> {
        self.col(k)
            .ok_or_else(|| Error::new(Kind::Format, k, "missing column"))
    }
    fn bytes(&self, k: &'static str) -> Result<[u8; 24]> {
        self.required::<FixedSizeBinaryArray>(k)?
            .value(self.i)
            .try_into()
            .map_err(format)
    }
    fn midnight(&self) -> i64 {
        i64::from(self.date) * 24 - self.st.offset_hours
    }
    pub(super) fn identity(&self) -> Result<()> {
        for (key, expected) in [("network", &self.st.network), ("station", &self.st.station)] {
            check(
                self.required::<StringArray>(key)?.value(self.i) == expected,
                key,
                "identity",
            )?;
        }
        check(
            self.required::<Date32Array>("date")?.value(self.i) == self.date,
            "date",
            "sequence",
        )?;
        let lo = (self.st.first_utc_hour - self.midnight()).clamp(0, 24);
        let hi = (self.st.end_utc_hour - self.midnight()).clamp(0, 24);
        check(
            self.required::<UInt32Array>("valid_hours")?.value(self.i)
                == (1u32 << hi) - (1u32 << lo),
            "valid_hours",
            "span",
        )
    }
    fn controls(&self) -> Result<Controls> {
        let number = |k| {
            self.col::<Float64Array>(k)
                .filter(|a| a.is_valid(self.i))
                .map(|a| a.value(self.i))
        };
        let grade = |k| {
            self.col::<Int32Array>(k)
                .filter(|a| a.is_valid(self.i))
                .map(|a| a.value(self.i))
        };
        let flag = |k| {
            self.col::<BooleanArray>(k)
                .filter(|a| a.is_valid(self.i))
                .map(|a| a.value(self.i))
        };
        let c = Controls {
            reported_tmin_c: number(CTRL[0]),
            reported_tmax_c: number(CTRL[1]),
            reported_precip_mm: number(CTRL[2]),
            tmin_grade: grade(CTRL[3]),
            tmax_grade: grade(CTRL[4]),
            precip_grade: grade(CTRL[5]),
            pulse_rejected: flag(CTRL[6]),
            timing_review: flag(CTRL[7]),
            porter_action: self
                .col::<StringArray>(CTRL[8])
                .filter(|a| a.is_valid(self.i))
                .map(|a| a.value(self.i).into()),
        };
        c.validate(&self.st.network)?;
        Ok(c)
    }
    fn encoded(&self, q: Query) -> Result<EncodedDay<'a>> {
        let mut d = EncodedDay::default();
        for (i, k) in MASKS.iter().enumerate() {
            if let Some(a) = self.col::<UInt32Array>(k) {
                d.masks[i] = a.value(self.i)
            }
        }
        for (i, k) in STATS.iter().enumerate() {
            if let Some(a) = self.col::<Float32Array>(k) {
                d.stats[i] = a.value(self.i)
            }
        }
        for (i, k) in TOTALS.iter().enumerate() {
            if let Some(a) = self.col::<Float64Array>(k) {
                d.totals[i] = a.value(self.i);
                check(
                    (d.totals[i] > 0.) == (d.masks[i + 1] != 0),
                    k,
                    "positive support",
                )?;
            }
        }
        if q.hourly {
            for f in Field::ALL {
                if q.fields.dependencies().has(f) {
                    d.codes[f as usize] = self.bytes(f.column())?
                }
            }
            if let Some(a) = self.col::<BinaryArray>("exact_hours") {
                d.exact = a.value(self.i)
            }
        }
        Ok(d)
    }
    fn summary(&self, q: Query, d: &EncodedDay) -> Result<Daily> {
        let f = q.fields;
        let pair = |i: usize| {
            f.has(PAIRS[i])
                .then(|| [d.stats[2 * i], d.stats[2 * i + 1]])
        };
        Ok(Daily {
            date: self.date,
            valid_hours: d.masks[0],
            wet_hours: f.has(Field::Precip).then_some(d.masks[1]),
            lit_hours: f.has(Field::Solar).then_some(d.masks[2]),
            direction_hours: f.has(Field::Direction).then_some(d.masks[3]),
            precip_total_mm: f.has(Field::Precip).then_some(d.totals[0]),
            solar_mj_m2: f.has(Field::Solar).then_some(d.totals[1]),
            temp_min_max_c: pair(0),
            rh_min_max_pct: pair(1),
            dew_min_max_c: pair(2),
            wind_mean_max_ms: pair(3),
            controls: (q.quality == Quality::Include)
                .then(|| self.controls())
                .transpose()?,
        })
    }
    pub(super) fn daily(&self, q: Query) -> Result<Daily> {
        let d = self.encoded(q)?;
        d.references()?;
        self.summary(q, &d)
    }
    fn flags(&self, mask: u32) -> Result<[Flags; 24]> {
        let mut bytes = [[0; 24]; 9];
        for (i, key) in FLAGS.iter().enumerate() {
            bytes[i] = self.bytes(key)?
        }
        let mut result = [Flags::default(); 24];
        for (h, f) in result.iter_mut().enumerate() {
            let [raw_mask, fill_mask, outside_mask, review_mask, grades_lo, grades_hi, rain_ingest, rain_control, rain_method] =
                bytes.map(|b| b[h]);
            *f = Flags {
                raw_mask,
                fill_mask,
                outside_mask,
                review_mask,
                grades_lo,
                grades_hi,
                rain_ingest,
                rain_control,
                rain_method,
            };
            check(
                mask & (1 << h) != 0 || *f == Flags::default(),
                "flags",
                "padding",
            )?;
            f.validate(self.st.network == "SNOTEL")?;
        }
        Ok(result)
    }
    pub(super) fn checked(&self, q: Query) -> Result<(Daily, Samples, Option<[Flags; 24]>)> {
        let d = self.encoded(q)?;
        let mut out = Samples::default();
        d.decode(q.fields, &mut out)?;
        let flags = (q.quality == Quality::Include)
            .then(|| self.flags(d.masks[0]))
            .transpose()?;
        Ok((self.summary(q, &d)?, out, flags))
    }
    pub(super) fn hours(&self, q: Query, range: &Range<i64>, out: &mut Vec<Hour>) -> Result<()> {
        let (d, s, flags) = self.checked(q)?;
        let controls = d.controls.map(std::sync::Arc::new);
        for h in 0..24 {
            let utc_hour = self.midnight() + h as i64;
            if !range.contains(&utc_hour) || d.valid_hours & (1 << h) == 0 {
                continue;
            }
            let val = |f| s.get(f, h).filter(|_| q.fields.has(f));
            out.push(Hour {
                utc_hour,
                date: self.date,
                local_hour: h as u8,
                valid_hours: d.valid_hours,
                temp_c: val(Field::Air),
                rh_pct: val(Field::Humidity),
                dew_c: val(Field::Dew),
                precip_mm: val(Field::Precip),
                wind_ms: val(Field::Speed),
                solar_j_m2: val(Field::Solar),
                wind_deg: val(Field::Direction),
                exact_mask: s.exact_mask() & q.fields.0,
                flags: flags.as_ref().map(|a| a[h]),
                controls: controls.clone(),
            });
        }
        Ok(())
    }
}
impl Controls {
    fn validate(&self, network: &str) -> Result<()> {
        if network == "GHCN" {
            let empty = Self {
                timing_review: self.timing_review,
                tmin_grade: self.tmin_grade.filter(|g| *g == 0),
                tmax_grade: self.tmax_grade.filter(|g| *g == 0),
                precip_grade: self.precip_grade.filter(|g| *g == 0),
                ..Default::default()
            };
            return check(self == &empty, "controls", "network");
        }
        check(self.timing_review.is_none(), "timing_review", "network")?;
        for n in [
            self.reported_tmin_c,
            self.reported_tmax_c,
            self.reported_precip_mm,
        ]
        .into_iter()
        .flatten()
        {
            check(n.is_finite(), "controls", "nonfinite")?;
        }
        check(
            self.reported_precip_mm.is_none_or(|v| v >= 0.),
            "reported_precip_mm",
            "negative",
        )?;
        for g in [self.tmin_grade, self.tmax_grade, self.precip_grade]
            .into_iter()
            .flatten()
        {
            check((0..=3).contains(&g), "controls", "grade")?;
        }
        Ok(())
    }
}
