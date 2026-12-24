//! Standalone mapped climate writer and conformance reader.
use super::*;
use crate::observed_parquet::{Calendar, Location, Pair};
use crate::provenance::{self, sha256_hex, DateV1, GenerationModeV1, SourceAuthorityV1};
use crate::runspec::{
    ArtifactProvenanceV2, ArtifactV2, ClimateHeaderV2, ClimateRowV2, GeneratedClimateV2,
};
use arrow_array::BooleanArray;
use chrono::{Datelike, NaiveDate};
use ParquetOutputError::InvalidArtifact as Invalid;

use crate::profile::GenerationProfile;
use crate::provenance::QcPolicyV1;

/// Logical Arrow schema for daily climate with one humidity pair and mask.
pub fn cli_parquet_schema_v2() -> Schema {
    let prefix = cli_parquet_schema_v1();
    let mut fields = prefix.fields().to_vec();
    fields.push(Arc::new(field(
        "humidity_method",
        DataType::Utf8,
        "1",
        "hourly humidity method",
    )));
    for (name, unit, desc) in [
        ("rhmin_pct", "%", "minimum daily relative humidity"),
        ("rhmax_pct", "%", "maximum daily relative humidity"),
        ("vpdmin_pa", "Pa", "minimum daily vapor pressure deficit"),
        ("vpdmax_pa", "Pa", "maximum daily vapor pressure deficit"),
    ] {
        fields.push(Arc::new(
            field(name, DataType::Float64, unit, desc).with_nullable(true),
        ));
    }
    fields.push(Arc::new(field(
        "source_observed",
        DataType::Boolean,
        "1",
        "producer observation mask",
    )));
    let mut metadata = prefix.metadata().clone();
    metadata.insert("cligen.output_schema_version".into(), "2".into());
    Schema::new_with_metadata(fields, metadata)
}

fn compact<T: serde::Serialize>(x: &T) -> Result<String, ParquetOutputError> {
    serde_json::to_string(x).map_err(|e| Invalid(e.to_string()))
}
fn footer(
    p: &ArtifactProvenanceV2,
    h: &ClimateHeaderV2,
) -> Result<Vec<KeyValue>, ParquetOutputError> {
    let station = &p.station.input_schema;
    Ok(vec![
        key_value("cligen.output_schema", CLI_PARQUET_SCHEMA_ID),
        key_value("cligen.output_schema_version", "2"),
        key_value(
            "cligen.provenance_schema_version",
            &p.provenance_schema_version.to_string(),
        ),
        key_value(
            "cligen.station_input_schema",
            &format!("{}/{}", station.id, station.version),
        ),
        key_value("cligen.station_model", "fixed_monthly_5_32_3"),
        key_value("cligen.generation_profile", &p.generation.profile),
        key_value("cligen.calendar", "proleptic_gregorian"),
        key_value("cligen.precipitation_representation", "parametric"),
        key_value("cligen.coverage", "complete_run"),
        key_value("cligen.writer.name", "cligen-rs"),
        key_value("cligen.writer.version", &p.producer.version),
        key_value("cligen.writer.parquet", PARQUET_WRITER_ID),
        key_value("cligen.provenance", &compact(p)?),
        key_value("cligen.climate_header", &compact(h)?),
    ])
}

fn batch(
    schema: SchemaRef,
    rows: &[ClimateRowV2],
    method: &str,
) -> Result<RecordBatch, ParquetOutputError> {
    let mut columns = prefix_columns(rows.iter().map(|r| &r.fields));
    columns.push(Arc::new(StringArray::from_iter_values(
        std::iter::repeat_n(method, rows.len()),
    )));
    for i in 0..4 {
        columns.push(Arc::new(Float64Array::from_iter(rows.iter().map(
            |r| match r.humidity {
                Pair::RhPct { min, max } => [Some(min), Some(max), None, None][i],
                Pair::VpdPa { min, max } => [None, None, Some(min), Some(max)][i],
            },
        ))));
    }
    columns.push(Arc::new(BooleanArray::from_iter(
        rows.iter().map(|r| Some(r.source_observed)),
    )));
    Ok(RecordBatch::try_new(schema, columns)?)
}
pub(crate) fn write_v2(file: File, climate: &GeneratedClimateV2) -> Result<(), ParquetOutputError> {
    let mut provenance = climate.provenance.clone();
    provenance.artifact = ArtifactV2::new(None);
    let schema = Arc::new(cli_parquet_schema_v2());
    let props = physical_properties(footer(&provenance, &climate.header)?)?;
    let mut writer = ArrowWriter::try_new(file, schema.clone(), Some(props))?;
    for chunk in climate.rows.chunks(PARQUET_MAX_ROW_GROUP_ROWS) {
        writer.write(&batch(
            schema.clone(),
            chunk,
            &provenance.effective_runspec.observed.humidity_method,
        )?)?;
        writer.flush()?;
    }
    writer.close()?;
    Ok(())
}

#[derive(Debug)]
pub struct ParquetReadbackV2 {
    pub header: ClimateHeaderV2,
    pub provenance: ArtifactProvenanceV2,
    pub rows: Vec<ClimateRowV2>,
}

/// Read a standalone climate v2 file without a station, YAML, or sidecars.
///
/// # Errors
/// Rejects inconsistent schema, header, provenance, humidity, identities or span.
pub fn read_cli_parquet_v2(path: &Path) -> Result<ParquetReadbackV2, ParquetOutputError> {
    let builder = ParquetRecordBatchReaderBuilder::try_new(File::open(path)?)?;
    let schema = cli_parquet_schema_v2();
    if builder.schema().fields() != schema.fields()
        || schema
            .metadata()
            .iter()
            .any(|(k, v)| builder.schema().metadata().get(k) != Some(v))
    {
        return Err(ParquetOutputError::Schema("expected climate v2".into()));
    }
    let keys: Vec<_> = builder
        .metadata()
        .file_metadata()
        .key_value_metadata()
        .into_iter()
        .flatten()
        .filter(|kv| kv.key.starts_with("cligen."))
        .cloned()
        .collect();
    let entries: Vec<_> = keys
        .iter()
        .map(|kv| (kv.key.clone(), kv.value.clone()))
        .collect();
    let header = serde_json::from_str(&required_footer_value(&entries, "cligen.climate_header")?)
        .map_err(|e| Invalid(e.to_string()))?;
    let provenance = serde_json::from_str(&required_footer_value(&entries, "cligen.provenance")?)
        .map_err(|e| Invalid(e.to_string()))?;
    if keys != footer(&provenance, &header)? {
        return Err(Invalid(
            "noncanonical or inconsistent climate v2 footer".into(),
        ));
    }
    validate_physical_policy(builder.metadata(), 23)?;
    validate_provenance(&provenance)?;
    validate_header(&provenance, &header)?;
    let mut rows = Vec::new();
    for batch in builder.build()? {
        decode(
            &batch?,
            &provenance.effective_runspec.observed.humidity_method,
            &mut rows,
        )?;
    }
    validate_rows(&rows, &provenance)?;
    Ok(ParquetReadbackV2 {
        header,
        provenance,
        rows,
    })
}

fn validate_provenance(p: &ArtifactProvenanceV2) -> Result<(), ParquetOutputError> {
    let e = &p.effective_runspec;
    let s = &e.observed;
    s.validate().map_err(Invalid)?;
    provenance::validate_station(&p.station, &e.station).map_err(|e| Invalid(e.to_string()))?;
    provenance::validate_output(&e.output).map_err(|e| Invalid(e.to_string()))?;
    provenance::validate_hash("observed.input_sha256", &s.input_sha256)
        .map_err(|e| Invalid(e.to_string()))?;
    provenance::validate_lexical_path("station.lexical_path", &e.station.lexical_path)
        .map_err(|e| Invalid(e.to_string()))?;
    let profile = match p.provenance_schema_version {
        2 => GenerationProfile::ObservedParquetV1,
        4 => GenerationProfile::ObservedParquetWepppyK10V1,
        _ => return Err(Invalid("unsupported mapped provenance version".into())),
    };
    if e.generation_profile != profile.id()
        || p.artifact != ArtifactV2::new(None)
        || p.source_authority != SourceAuthorityV1::cligen_5_32_3()
        || p.producer.name != "cligen-rs"
        || p.producer.repository != provenance::PRODUCER_REPOSITORY
        || p.producer.version.is_empty()
        || p.effective_runspec_sha256 != sha256_hex(compact(e)?.as_bytes())
        || p.generation != e.generation()
        || e.mode != GenerationModeV1::Observed
        || p.observed_input.schema != s.schema
        || p.observed_input.input_sha256 != s.input_sha256
        || e.cligen_runspec != 1
        || e.output.parquet_lexical_path.is_none()
        || !profile.matches_marker(&e.output.command_echo, e.qc_filter == QcPolicyV1::Off)
    {
        return Err(Invalid("inconsistent climate v2 provenance".into()));
    }
    Ok(())
}
fn validate_header(
    p: &ArtifactProvenanceV2,
    h: &ClimateHeaderV2,
) -> Result<(), ParquetOutputError> {
    let e = &p.effective_runspec;
    let g = match e.observed.location {
        Location::Station(_) => p.diagnostics.station_location,
        Location::Target(g) => g,
    };
    p.diagnostics.station_location.validate().map_err(Invalid)?;
    if h.observed_years < 0
        || h.station_id.is_empty()
        || h.burn > 99999
        || [
            h.monthly_tmax_c,
            h.monthly_tmin_c,
            h.monthly_solar_langley_per_day,
            h.monthly_precip_mm,
        ]
        .iter()
        .flatten()
        .any(|&v| v != f64::from(v as f32))
    {
        return Err(Invalid("invalid donor header".into()));
    }
    if (h.isim, h.itemp) != (1, 0)
        || !matches!(h.igcode, 0 | 1)
        || h.version != f64::from(5.323_f32)
        || h.station_id != p.diagnostics.station_id
        || h.latitude_deg != g.latitude_deg
        || h.longitude_deg != g.longitude_deg
        || h.elevation_m != g.elevation_m
        || h.begin_year != e.begin_year
        || h.simulated_years != e.years
        || h.command_echo != e.output.command_echo
        || u32::try_from(h.burn) != Ok(e.burn)
        || h.interpolation != e.interpolation_id()
        || p.diagnostics.climate_header_sha256 != sha256_hex(compact(h)?.as_bytes())
    {
        return Err(Invalid("header and provenance disagree".into()));
    }
    Ok(())
}

fn decode(
    b: &RecordBatch,
    method: &str,
    rows: &mut Vec<ClimateRowV2>,
) -> Result<(), ParquetOutputError> {
    let methods = strings(b, 17)?;
    let pairs = (18..22)
        .map(|i| float64(b, i))
        .collect::<Result<Vec<_>, _>>()?;
    let mask = downcast::<BooleanArray>(b, 22, "Boolean")?;
    for (i, fields) in rows_from_batch(b)?.into_iter().enumerate() {
        let values = [0, 1, 2, 3].map(|k| pairs[k].is_valid(i).then(|| pairs[k].value(i)));
        let humidity = match (methods.value(i), values) {
            ("melodist_h4_v1", [Some(min), Some(max), None, None]) => Pair::RhPct { min, max },
            ("linear_vpd_v1", [None, None, Some(min), Some(max)]) => Pair::VpdPa { min, max },
            _ => return Err(Invalid("missing or mixed humidity pair".into())),
        };
        if methods.value(i) != method {
            return Err(Invalid("humidity method mismatch".into()));
        }
        humidity.validate().map_err(Invalid)?;
        rows.push(ClimateRowV2 {
            fields,
            humidity,
            source_observed: mask.value(i),
        });
    }
    Ok(())
}
fn validate_rows(
    rows: &[ClimateRowV2],
    p: &ArtifactProvenanceV2,
) -> Result<(), ParquetOutputError> {
    let e = &p.effective_runspec;
    let mut date =
        NaiveDate::from_ymd_opt(e.begin_year, 1, 1).ok_or_else(|| Invalid("bad start".into()))?;
    let mut observed = 0;
    let mut wet = 0;
    for (i, r) in rows.iter().enumerate() {
        let f = &r.fields;
        if f.sim_day_index != i as i32 + 1
            || (f.year, f.month, f.day_of_month)
                != (date.year(), date.month() as i8, date.day() as i8)
            || f.generation_profile != e.generation_profile
            || f.run_id != p.effective_runspec_sha256
            || f.station_parameter_set_sha256 != p.station.parameter_set_sha256
        {
            return Err(Invalid(format!("identity or date mismatch at {date}")));
        }
        validate_numbers(f, &e.observed)?;
        date = date
            .succ_opt()
            .ok_or_else(|| Invalid("date overflow".into()))?;
        observed += usize::from(r.source_observed);
        wet += usize::from(f.precip_mm > 0.);
    }
    let d = &p.diagnostics;
    let derived = matches!(
        e.observed.humidity,
        crate::observed_parquet::Method::DailyTdewV1 | crate::observed_parquet::Method::DailyVpV1
    );
    if d.saturated_at_tmax > d.saturated_at_tmin
        || d.saturated_at_tmin > rows.len()
        || (!derived && d.saturated_at_tmin != 0)
    {
        return Err(Invalid("invalid saturation counts".into()));
    }
    if observed != d.observed_days
        || rows.len() - observed != d.masked_days
        || wet != d.typed_wet_days
        || d.text_wet_days > wet
        || (e.observed.calendar == Calendar::GregorianV1 && d.masked_days != 0)
    {
        return Err(Invalid("invalid observation or projection counts".into()));
    }
    validate_span_v2(rows.len(), date, p)
}
fn validate_span_v2(
    len: usize,
    end: NaiveDate,
    p: &ArtifactProvenanceV2,
) -> Result<(), ParquetOutputError> {
    let e = &p.effective_runspec;
    if !(1..=99999).contains(&e.begin_year)
        || e.begin_year.checked_add(e.years) != Some(end.year())
        || end.year() > 100000
        || end.ordinal() != 1
        || p.actual.emitted_day_count != len as u64
        || p.actual.coverage != CoverageV1::CompleteRun
        || p.actual.first_date
            != Some(DateV1 {
                year: e.begin_year,
                month: 1,
                day: 1,
            })
        || p.actual.last_date
            != Some(DateV1 {
                year: end.year() - 1,
                month: 12,
                day: 31,
            })
    {
        return Err(Invalid("invalid climate span".into()));
    }
    Ok(())
}
fn validate_numbers(
    f: &ClimateRowV1,
    s: &crate::observed_parquet::Selection,
) -> Result<(), ParquetOutputError> {
    for (name, v) in f.numeric_values() {
        let generated = match name {
            "duration_h" | "time_to_peak_fraction" | "peak_intensity_ratio" => true,
            "solar_langley_day" => s.generated_solar,
            "wind_velocity_m_s" | "wind_direction_deg" => s.generated_wind,
            _ => false,
        };
        if !v.is_finite() || (generated && v != f64::from(v as f32)) {
            return Err(Invalid(format!("invalid {name}")));
        }
    }
    if f.precip_mm < 0.
        || f.tmin_c > f.tmax_c
        || f.solar_langley_day < 0.
        || f.wind_velocity_m_s < 0.
        || !(0.0..=360.).contains(&f.wind_direction_deg)
    {
        return Err(Invalid("invalid weather domain".into()));
    }
    Ok(())
}
