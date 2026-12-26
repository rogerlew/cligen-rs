//! Resolve UTC interval starts against the validated daily labels, in file order.
use super::{reader, temperature, validate_file, Weather};
use arrow_array::Array;
use arrow_schema::DataType;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Air {
    pub column: String,
    pub unit: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mapping {
    pub parquet: String,
    pub source: String,
    pub timestamp_utc: String,
    pub utc_offset_minutes: i16,
    pub air_temperature: Air,
    pub method: String,
}

#[derive(Debug, Clone)]
pub(crate) struct Series {
    pub mapping: Mapping,
    pub input_sha256: String,
    pub air: Vec<[f64; 24]>,
}

impl Mapping {
    pub(crate) fn validate(&self) -> Result<(), String> {
        validate_file(&self.parquet, &self.source)?;
        let binding = &self.air_temperature;
        if self.timestamp_utc.is_empty()
            || binding.column.is_empty()
            || self.timestamp_utc == binding.column
        {
            return Err("missing or ambiguous hourly column names".into());
        }
        if !(-840..=840).contains(&self.utc_offset_minutes)
            || !matches!(binding.unit.as_str(), "degC" | "degF" | "K")
            || self.method != "bounded_smooth_v1"
        {
            return Err("invalid UTC offset, temperature unit or reconstruction method".into());
        }
        Ok(())
    }

    pub(crate) fn read(&self, path: &Path, days: &[Weather]) -> Result<Series, String> {
        let (builder, input_sha256) = reader::open(path)?;
        let binding = &self.air_temperature;
        let projection = reader::projection(
            &builder,
            [
                ("timestamp_utc", self.timestamp_utc.as_str()),
                ("air_temperature", binding.column.as_str()),
            ],
        )?;
        let batches = builder
            .with_projection(projection)
            .build()
            .map_err(|e| e.to_string())?;
        let start = days[0]
            .date
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc()
            .timestamp()
            - i64::from(self.utc_offset_minutes) * 60;
        let mut donor = [0.; 24];
        let mut targets = Vec::with_capacity(days.len());
        let mut n = 0;
        for batch in batches {
            let batch = batch.map_err(|e| e.to_string())?;
            let times = batch
                .column_by_name(&self.timestamp_utc)
                .ok_or("missing UTC column")?;
            let temperatures = batch
                .column_by_name(&binding.column)
                .ok_or("missing temperature column")?;
            for i in 0..batch.num_rows() {
                let day = days.get(n / 24).ok_or("extra hourly rows")?;
                let expected = start + n as i64 * 3600;
                if utc_seconds(times.as_ref(), i) != Some(expected) {
                    return Err(format!(
                        "row {} {:?}: expected {} local hour {} (UTC second {expected})",
                        n + 1,
                        self.timestamp_utc,
                        day.date,
                        n % 24
                    ));
                }
                let value = reader::number(temperatures.as_ref(), i)
                    .map(|x| reader::celsius(x, &binding.unit))
                    .filter(|x| x.is_finite())
                    .ok_or_else(|| {
                        format!(
                            "row {} {} {:?}: invalid temperature",
                            n + 1,
                            day.date,
                            binding.column
                        )
                    })?;
                donor[n % 24] = value;
                if n % 24 == 23 {
                    targets.push(temperature::targets(day, &donor)?);
                }
                n += 1;
            }
        }
        if n != days.len() * 24 {
            return Err(format!(
                "incomplete hourly file: {} of {} rows",
                n,
                days.len() * 24
            ));
        }
        let air = temperature::reconstruct(&targets)?;
        Ok(Series {
            mapping: self.clone(),
            input_sha256,
            air,
        })
    }
}

fn utc_seconds(a: &dyn Array, i: usize) -> Option<i64> {
    match a.data_type() {
        DataType::Timestamp(unit, Some(zone))
            if matches!(zone.as_ref(), "UTC" | "+00:00") && a.is_valid(i) =>
        {
            reader::timestamp(a, i, unit)
        }
        _ => None,
    }
}
