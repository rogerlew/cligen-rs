//! Standalone hourly air column. The daily prefix and metadata checks live in v2.
use super::*;
use crate::runspec::hourly_digest;
use arrow_array::FixedSizeListArray;

fn element() -> Arc<Field> {
    Arc::new(Field::new("element", DataType::Float64, false))
}

/// Arrow schema for 24 local-standard temperatures after the daily v2 fields.
pub fn cli_parquet_schema_v3() -> Schema {
    let prefix = cli_parquet_schema_v2();
    let mut fields = prefix.fields().to_vec();
    fields.push(Arc::new(field(
        "hourly_air_c",
        DataType::FixedSizeList(element(), 24),
        "degree_Celsius",
        "local standard receiving hours 00 through 23",
    )));
    let mut meta = prefix.metadata().clone();
    meta.insert("cligen.output_schema_version".into(), "3".into());
    Schema::new_with_metadata(fields, meta)
}

pub(super) fn column(air: &[[f64; 24]]) -> Result<ArrayRef, ParquetOutputError> {
    let values = Float64Array::from(air.as_flattened().to_vec());
    Ok(Arc::new(FixedSizeListArray::try_new(
        element(),
        24,
        Arc::new(values),
        None,
    )?))
}

pub(super) fn append(
    batch: &RecordBatch,
    air: &mut Vec<[f64; 24]>,
) -> Result<(), ParquetOutputError> {
    let lists = downcast::<FixedSizeListArray>(batch, 23, "hourly_air_c")?;
    let values = lists
        .values()
        .as_any()
        .downcast_ref::<Float64Array>()
        .ok_or_else(|| Invalid("expected hourly doubles".into()))?;
    if lists.null_count() != 0 || values.null_count() != 0 {
        return Err(Invalid("null hourly air".into()));
    }
    // Exact schema comparison requires a fixed width of 24 before decoding.
    let (days, _) = values.values().as_chunks::<24>();
    air.extend_from_slice(days);
    Ok(())
}

pub(super) fn validate_air(
    rows: &[ClimateRowV2],
    air: &[[f64; 24]],
    digest: &str,
) -> Result<(), ParquetOutputError> {
    if rows.len() != air.len() || hourly_digest(air) != digest {
        return Err(Invalid("hourly air count or digest mismatch".into()));
    }
    for (r, x) in rows.iter().zip(air) {
        let f = &r.fields;
        if !x.contains(&f.tmin_c)
            || !x.contains(&f.tmax_c)
            || !x.iter().all(|t| (f.tmin_c..=f.tmax_c).contains(t))
        {
            return Err(Invalid(format!(
                "invalid hourly air on day {}",
                f.sim_day_index
            )));
        }
    }
    Ok(())
}

/// Standalone v3 forcing, one array per daily row.
#[derive(Debug)]
pub struct ParquetReadbackV3 {
    pub daily: ParquetReadbackV2,
    pub hourly_air_c: Vec<[f64; 24]>,
}

/// Decode standalone daily forcing and local-standard hourly air (degrees Celsius).
///
/// # Errors
/// Rejects other layouts, inconsistent lineage, daily validation errors,
/// damaged air samples or disagreement with daily temperature extrema.
pub fn read_cli_parquet_v3(path: &Path) -> Result<ParquetReadbackV3, ParquetOutputError> {
    let (daily, hourly_air_c) = read_climate(path, true)?;
    Ok(ParquetReadbackV3 {
        daily,
        hourly_air_c,
    })
}

pub(super) fn validate_binding(p: &ArtifactProvenanceV2) -> Result<(), ParquetOutputError> {
    let e = &p.effective_runspec;
    match (p.provenance_schema_version, &e.hourly, p.hourly_digest()) {
        (2 | 4, None, None) => Ok(()),
        (6, Some(h), Some(_)) => {
            h.mapping.validate().map_err(Invalid)?;
            provenance::validate_hash("hourly.input_sha256", &h.input_sha256)
                .map_err(|e| Invalid(e.to_string()))?;
            if h.seed_set != crate::runspec::HourlySelection::SEED_SET
                || h.mapping.parquet == e.observed.lexical_path
            {
                return Err(Invalid("invalid hourly seed set or aliased input".into()));
            }
            Ok(())
        }
        _ => Err(Invalid(
            "hourly declaration disagrees with provenance version".into(),
        )),
    }
}
