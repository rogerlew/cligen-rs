//! Project mapped roots only. Validate the complete Gregorian axis across batches.
use super::*;
use arrow_array::{cast::AsArray, types::*, Array, RecordBatch};
use arrow_schema::{DataType, TimeUnit};
use bytes::Bytes;
use chrono::{DateTime, Datelike};
use parquet::{
    arrow::{arrow_reader::ParquetRecordBatchReaderBuilder, ProjectionMask},
    basic::Compression,
};
use std::path::Path;

pub(crate) fn read(path: &Path, mut selection: Selection) -> Result<Series, String> {
    let (builder, hash) = open(path)?;
    selection.input_sha256 = hash;
    let projection = projection(
        &builder,
        selection
            .columns
            .iter()
            .map(|c| (c.role, c.column.as_str())),
    )?;
    read_daily(builder.with_projection(projection), selection)
}

pub(super) fn open(
    path: &Path,
) -> Result<(ParquetRecordBatchReaderBuilder<Bytes>, String), String> {
    if !path.is_file() {
        return Err("expected a regular file".into());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let hash = crate::provenance::sha256_hex(&bytes);
    let builder =
        ParquetRecordBatchReaderBuilder::try_new(Bytes::from(bytes)).map_err(|e| e.to_string())?;
    Ok((builder, hash))
}

fn read_daily(
    builder: ParquetRecordBatchReaderBuilder<Bytes>,
    selection: Selection,
) -> Result<Series, String> {
    let reader = builder.build().map_err(|e| e.to_string())?;
    let mut series = Series {
        selection,
        days: Vec::new(),
        begin_year: 0,
        years: 0,
        saturated_at_tmin: 0,
        saturated_at_tmax: 0,
    };
    for batch in reader {
        let batch =
            batch.map_err(|e| format!("{e}, mapped columns {:?}", series.selection.columns))?;
        append(&mut series, &batch)?;
    }
    let last = series.days.last().ok_or("empty daily file")?.date;
    if last.month() != 12 || last.day() != 31 {
        return Err(format!(
            "row {} {:?}: partial year ending {last}, expected December 31",
            series.days.len(),
            series.selection.columns[0]
        ));
    }
    series.years = last.year() - series.begin_year + 1;
    Ok(series)
}

pub(super) fn projection<'a, R: std::fmt::Debug>(
    builder: &ParquetRecordBatchReaderBuilder<Bytes>,
    names: impl IntoIterator<Item = (R, &'a str)>,
) -> Result<ProjectionMask, String> {
    let schema = builder.schema();
    let climate = crate::parquet_output::CLI_PARQUET_SCHEMA_ID;
    if schema
        .metadata()
        .get("cligen.output_schema")
        .is_some_and(|v| v == climate)
        || builder
            .metadata()
            .file_metadata()
            .key_value_metadata()
            .into_iter()
            .flatten()
            .any(|kv| kv.key == "cligen.output_schema" && kv.value.as_deref() == Some(climate))
    {
        return Err("CLIGEN climate output cannot supply observed weather".into());
    }
    let mut roots = Vec::new();
    for (role, name) in names {
        let mut found = schema
            .fields()
            .iter()
            .enumerate()
            .filter(|(_, f)| f.name() == name);
        let Some((i, field)) = found.next() else {
            return Err(format!("missing {role:?} column {name:?}"));
        };
        if found.next().is_some() || field.data_type().is_nested() {
            return Err(format!("ambiguous or nested {role:?} column {name:?}"));
        }
        roots.push(i);
    }
    let mask = ProjectionMask::roots(builder.parquet_schema(), roots);
    for group in builder.metadata().row_groups() {
        for (i, column) in group.columns().iter().enumerate() {
            if mask.leaf_included(i)
                && !matches!(
                    column.compression(),
                    Compression::UNCOMPRESSED | Compression::SNAPPY | Compression::ZSTD(_)
                )
            {
                return Err(format!(
                    "unsupported {:?} for {}",
                    column.compression(),
                    column.column_path()
                ));
            }
        }
    }
    Ok(mask)
}

pub(super) fn timestamp(array: &dyn Array, i: usize, unit: &TimeUnit) -> Option<i64> {
    let (raw, factor) = match unit {
        TimeUnit::Second => (array.as_primitive::<TimestampSecondType>().value(i), 1),
        TimeUnit::Millisecond => (
            array.as_primitive::<TimestampMillisecondType>().value(i),
            1000,
        ),
        TimeUnit::Microsecond => (
            array.as_primitive::<TimestampMicrosecondType>().value(i),
            1_000_000,
        ),
        TimeUnit::Nanosecond => (
            array.as_primitive::<TimestampNanosecondType>().value(i),
            1_000_000_000,
        ),
    };
    (raw % factor == 0).then_some(raw / factor)
}

fn date(array: &dyn Array, i: usize) -> Option<NaiveDate> {
    if array.is_null(i) {
        return None;
    }
    let seconds = match array.data_type() {
        DataType::Date32 => i64::from(array.as_primitive::<Date32Type>().value(i)) * 86400,
        DataType::Utf8 => {
            let text = array.as_string::<i32>().value(i);
            let date = NaiveDate::parse_from_str(text, "%Y-%m-%d").ok()?;
            return (date.to_string() == text && text.len() == 10).then_some(date);
        }
        DataType::Timestamp(unit, None) => timestamp(array, i, unit)?,
        _ => return None,
    };
    if seconds % 86400 != 0 {
        return None;
    }
    Some(DateTime::from_timestamp(seconds, 0)?.date_naive())
}

pub(super) fn number(a: &dyn Array, i: usize) -> Option<f64> {
    if a.is_null(i) {
        return None;
    }
    let integer = match a.data_type() {
        DataType::Float32 => return Some(a.as_primitive::<Float32Type>().value(i).into()),
        DataType::Float64 => return Some(a.as_primitive::<Float64Type>().value(i)),
        DataType::Int8 => i128::from(a.as_primitive::<Int8Type>().value(i)),
        DataType::Int16 => i128::from(a.as_primitive::<Int16Type>().value(i)),
        DataType::Int32 => i128::from(a.as_primitive::<Int32Type>().value(i)),
        DataType::Int64 => i128::from(a.as_primitive::<Int64Type>().value(i)),
        DataType::UInt8 => i128::from(a.as_primitive::<UInt8Type>().value(i)),
        DataType::UInt16 => i128::from(a.as_primitive::<UInt16Type>().value(i)),
        DataType::UInt32 => i128::from(a.as_primitive::<UInt32Type>().value(i)),
        DataType::UInt64 => i128::from(a.as_primitive::<UInt64Type>().value(i)),
        _ => return None,
    };
    let value = integer as f64;
    (value as i128 == integer).then_some(value)
}

pub(super) fn celsius(x: f64, unit: &str) -> f64 {
    match unit {
        "K" => x - 273.15,
        "degF" => (x - 32.) * 5. / 9.,
        _ => x,
    }
}
fn convert(x: f64, col: &Column) -> Result<f64, String> {
    let y = match col.unit.as_str() {
        "K" | "degF" => celsius(x, &col.unit),
        "fraction" | "hPa" => x * 100.,
        "kPa" => x * 1000.,
        "MJ/m2/day" => x * (1_000_000. / 41840.),
        "J/m2/day" => x / 41840.,
        _ => x,
    };
    let valid = match col.role {
        PrecipMm | SolarLangleyDay | WindVelocityMS => y >= 0.,
        WindDirectionDeg => (0.0..=360.).contains(&y),
        _ => true,
    };
    if y.is_finite() && valid {
        Ok(y)
    } else {
        Err(format!("invalid value {x} for {col:?}"))
    }
}

fn append(series: &mut Series, batch: &RecordBatch) -> Result<(), String> {
    let spec = &series.selection;
    let columns: Vec<_> = spec
        .columns
        .iter()
        .map(|col| {
            let array = batch
                .column_by_name(&col.column)
                .ok_or_else(|| format!("missing {col:?}"))?;
            Ok::<_, String>((col, array.as_ref()))
        })
        .collect::<Result<_, _>>()?;
    for i in 0..batch.num_rows() {
        let row = series.days.len() + 1;
        let day = date(columns[0].1, i)
            .ok_or_else(|| format!("row {row}: invalid midnight date {:?}", columns[0].0))?;
        if row == 1 {
            series.begin_year = day.year()
        }
        let expected = match series.days.last() {
            None => NaiveDate::from_ymd_opt(day.year(), 1, 1),
            Some(last) => last.date.succ_opt(),
        };
        if expected != Some(day) || !(1..=99999).contains(&day.year()) {
            return Err(format!(
                "row {row}: {:?} got {day}, expected {expected:?}",
                columns[0].0
            ));
        }
        let (weather, exceeded) = weather(day, &columns[1..], spec.humidity, i)
            .map_err(|e| format!("row {row} {day}: {e}, bindings {:?}", spec.columns))?;
        series.saturated_at_tmin += usize::from(exceeded[0]);
        series.saturated_at_tmax += usize::from(exceeded[1]);
        series.days.push(weather);
    }
    Ok(())
}

fn weather(
    date: NaiveDate,
    columns: &[(&Column, &dyn Array)],
    method: Method,
    i: usize,
) -> Result<(Weather, [bool; 2]), String> {
    let mut observed = true;
    let mut values = [None; WindDirectionDeg as usize + 1];
    for &(col, array) in columns {
        if col.role == SourceObserved {
            if array.is_null(i) || array.data_type() != &DataType::Boolean {
                return Err(format!("expected Boolean {col:?}"));
            }
            observed = array.as_boolean().value(i);
        } else {
            let x = number(array, i).ok_or_else(|| format!("null or inexact numeric {col:?}"))?;
            values[col.role as usize] = Some(convert(x, col)?);
        }
    }
    let get = |r: Role| values[r as usize].expect("required role");
    let (precip, tmin, tmax) = (get(PrecipMm), get(TminC), get(TmaxC));
    if tmin > tmax {
        return Err("reversed temperature extrema".into());
    }
    let storm = [
        (precip / 25.4) as f32,
        (tmax * 9. / 5. + 32.) as f32,
        (tmin * 9. / 5. + 32.) as f32,
    ];
    if !storm.iter().all(|x| x.is_finite()) || (precip > 0. && storm[0] == 0.) {
        return Err("unrepresentable storm input".into());
    }
    let daily = humidity::derive(method, &values)?;
    let solar = values[SolarLangleyDay as usize];
    let wind = values[WindVelocityMS as usize].zip(values[WindDirectionDeg as usize]);
    Ok((
        Weather {
            date,
            observed,
            precip,
            tmin,
            tmax,
            tdew: daily.td,
            solar,
            wind,
            humidity: daily.pair,
            storm,
        },
        daily.exceeded,
    ))
}

#[cfg(test)]
mod tests {
    use super::{date, number};
    use arrow_array::*;
    #[test]
    fn exact_integer_conversion_includes_wide_values_and_rejects_rounding() {
        let arrays: Vec<Box<dyn Array>> = vec![
            Box::new(Int8Array::from(vec![7])),
            Box::new(Int16Array::from(vec![7])),
            Box::new(Int32Array::from(vec![7])),
            Box::new(Int64Array::from(vec![7])),
            Box::new(UInt8Array::from(vec![7])),
            Box::new(UInt16Array::from(vec![7])),
            Box::new(UInt32Array::from(vec![7])),
            Box::new(UInt64Array::from(vec![7])),
            Box::new(Float32Array::from(vec![7.])),
            Box::new(Float64Array::from(vec![7.])),
        ];
        for a in arrays {
            assert_eq!(number(a.as_ref(), 0), Some(7.));
        }
        let a = UInt64Array::from(vec![1 << 63, (1 << 53) + 1, u64::MAX]);
        assert_eq!(number(&a, 0), Some((1_u64 << 63) as f64));
        assert_eq!(number(&a, 1), None);
        assert_eq!(number(&a, 2), None);
        assert_eq!(number(&StringArray::from(vec!["7"]), 0), None);
    }
    #[test]
    fn timestamp_precision_and_civil_day_are_independent() {
        let arrays: Vec<Box<dyn Array>> = vec![
            Box::new(TimestampSecondArray::from(vec![-86400, 1])),
            Box::new(TimestampMillisecondArray::from(vec![-86400000, 1])),
            Box::new(TimestampMicrosecondArray::from(vec![-86400000000, 1])),
            Box::new(TimestampNanosecondArray::from(vec![-86400000000000, 1])),
            Box::new(StringArray::from(vec!["1969-12-31", "1969-2-01"])),
        ];
        for a in arrays {
            assert_eq!(date(a.as_ref(), 0).unwrap().to_string(), "1969-12-31");
            assert!(date(a.as_ref(), 1).is_none());
        }
        assert!(date(&TimestampSecondArray::from(vec![0]).with_timezone("UTC"), 0).is_none());
    }
}
