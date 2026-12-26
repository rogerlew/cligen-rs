//! Standalone mapped and continuous climate writer and conformance reader.
use super::*;
#[path = "v3.rs"]
mod v3;
use crate::observed_parquet::{generated_rh, Calendar, Geometry, Location, Pair, Selection};
use crate::provenance::{self, sha256_hex, DateV1, GenerationModeV1, SourceAuthorityV1};
use crate::runspec::{
    ArtifactProvenanceV2, ArtifactV2, ClimateHeaderV2, ClimateRowV2, GeneratedClimateV2,
};
use arrow_array::BooleanArray;
use chrono::{Datelike, NaiveDate};
pub use v3::{cli_parquet_schema_v3, read_cli_parquet_v3, ParquetReadbackV3};
use ParquetOutputError::InvalidArtifact as Invalid;

use crate::profile::GenerationProfile;
use crate::provenance::{ActualOutputV1, EffectiveOutputV1, EffectiveStationV1, QcPolicyV1};
use crate::runspec::{
    runtime_interpolation, GeneratedHumidity, GenerationV2, StochasticProvenanceV5,
};
use serde::{de::DeserializeOwned, Serialize};

#[cfg(test)]
#[path = "stochastic_tests.rs"]
mod stochastic_tests;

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
fn footer<E: Serialize, D: Serialize, O: Serialize>(
    p: &ArtifactProvenanceV2<E, D, O>,
    h: &ClimateHeaderV2,
) -> Result<Vec<KeyValue>, ParquetOutputError> {
    let station = &p.station.input_schema;
    Ok(vec![
        key_value("cligen.output_schema", CLI_PARQUET_SCHEMA_ID),
        key_value(
            "cligen.output_schema_version",
            &p.artifact.output_schema.version,
        ),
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
    air: Option<&[[f64; 24]]>,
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
    if let Some(air) = air {
        columns.push(v3::column(air)?);
    }
    Ok(RecordBatch::try_new(schema, columns)?)
}
// Family-specific contracts share a single Arrow codec and publication path.
pub(crate) trait Envelope: Clone + PartialEq + Serialize + DeserializeOwned {
    fn hourly_digest(&self) -> Option<&str> {
        None
    }
    fn embedded(&self) -> Self;
    fn keys(&self, h: &ClimateHeaderV2) -> Result<Vec<KeyValue>, ParquetOutputError>;
    fn method(&self) -> &str;
    fn check_metadata(&self, h: &ClimateHeaderV2) -> Result<(), ParquetOutputError>;
    fn check_rows(
        &self,
        rows: &[ClimateRowV2],
        h: &ClimateHeaderV2,
    ) -> Result<(), ParquetOutputError>;
}

impl Envelope for ArtifactProvenanceV2 {
    fn hourly_digest(&self) -> Option<&str> {
        self.diagnostics.hourly_air_sha256.as_deref()
    }
    fn embedded(&self) -> Self {
        Self {
            artifact: ArtifactV2::mapped_parquet(self.hourly_digest().is_some()),
            ..self.clone()
        }
    }
    fn keys(&self, h: &ClimateHeaderV2) -> Result<Vec<KeyValue>, ParquetOutputError> {
        footer(self, h)
    }
    fn method(&self) -> &str {
        &self.effective_runspec.observed.humidity_method
    }
    fn check_metadata(&self, h: &ClimateHeaderV2) -> Result<(), ParquetOutputError> {
        validate_provenance(self)?;
        let e = &self.effective_runspec;
        let d = &self.diagnostics;
        let g = match e.observed.location {
            Location::Station(_) => d.station_location,
            Location::Target(g) => g,
        };
        d.station_location.validate().map_err(Invalid)?;
        validate_header(
            h,
            &self.generation,
            &e.output,
            (e.begin_year, e.years),
            g,
            &d.station_id,
            &d.climate_header_sha256,
        )
    }
    fn check_rows(
        &self,
        rows: &[ClimateRowV2],
        h: &ClimateHeaderV2,
    ) -> Result<(), ParquetOutputError> {
        let counts = validate_rows(rows, self, h, Some(&self.effective_runspec.observed))?;
        validate_mapped_counts(rows, self, counts)
    }
}

impl Envelope for StochasticProvenanceV5 {
    fn embedded(&self) -> Self {
        Self {
            artifact: ArtifactV2::stochastic(None),
            ..self.clone()
        }
    }
    fn keys(&self, h: &ClimateHeaderV2) -> Result<Vec<KeyValue>, ParquetOutputError> {
        footer(self, h)
    }
    fn method(&self) -> &str {
        &self.effective_runspec.humidity.method
    }
    fn check_metadata(&self, h: &ClimateHeaderV2) -> Result<(), ParquetOutputError> {
        let e = &self.effective_runspec;
        let profile = [
            GenerationProfile::StochasticParquetV1,
            GenerationProfile::StochasticParquetWepppyK10V1,
        ]
        .into_iter()
        .find(|p| p.id() == e.generation_profile)
        .ok_or_else(|| Invalid("unsupported continuous climate profile".into()))?;
        validate_common(self, &e.station, &e.output)?;
        if self.provenance_schema_version != 5
            || self.artifact != ArtifactV2::stochastic(None)
            || self.generation != e.generation(profile)
            || e.mode != GenerationModeV1::Continuous
            || e.cligen_runspec != 1
            || e.humidity != GeneratedHumidity::daily_tdew()
            || !profile.matches_marker(&e.output.command_echo, e.qc_filter == QcPolicyV1::Off)
        {
            return Err(Invalid("inconsistent continuous climate provenance".into()));
        }
        let d = &self.diagnostics;
        let g = d.station_location;
        g.validate().map_err(Invalid)?;
        if h.observed_years != d.station_observed_years
            || g.latitude_deg != f64::from(g.latitude_deg as f32)
            || g.longitude_deg != f64::from(g.longitude_deg as f32)
            || g.elevation_m != f64::from(g.elevation_m as i32)
        {
            return Err(Invalid("invalid continuous donor".into()));
        }
        validate_header(
            h,
            &self.generation,
            &e.output,
            (e.begin_year, e.years),
            g,
            &d.station_id,
            &d.climate_header_sha256,
        )
    }
    fn check_rows(
        &self,
        rows: &[ClimateRowV2],
        h: &ClimateHeaderV2,
    ) -> Result<(), ParquetOutputError> {
        let c = validate_rows(rows, self, h, None)?;
        let d = &self.diagnostics;
        if c.observed != 0
            || d.observed_days != 0
            || rows.len() != d.generated_days
            || c.wet != d.typed_wet_days
            || c.printed != d.text_wet_days
            || c.cold != d.saturated_at_tmin
            || c.warm != d.saturated_at_tmax
        {
            return Err(Invalid(
                "invalid generated coverage or weather counts".into(),
            ));
        }
        Ok(())
    }
}

pub(crate) fn write_climate<P: Envelope>(
    file: File,
    climate: &GeneratedClimateV2<P>,
    air: Option<&[[f64; 24]]>,
) -> Result<(), ParquetOutputError> {
    let provenance = climate.provenance.embedded();
    let schema = Arc::new(if air.is_some() {
        cli_parquet_schema_v3()
    } else {
        cli_parquet_schema_v2()
    });
    let props = physical_properties(provenance.keys(&climate.header)?)?;
    let mut writer = ArrowWriter::try_new(file, schema.clone(), Some(props))?;
    for (i, chunk) in climate.rows.chunks(PARQUET_MAX_ROW_GROUP_ROWS).enumerate() {
        let start = i * PARQUET_MAX_ROW_GROUP_ROWS;
        let hours = air.map(|a| &a[start..start + chunk.len()]);
        writer.write(&batch(schema.clone(), chunk, provenance.method(), hours)?)?;
        writer.flush()?;
    }
    writer.close()?;
    Ok(())
}

#[derive(Debug)]
pub struct ParquetReadbackV2<P = ArtifactProvenanceV2> {
    pub header: ClimateHeaderV2,
    pub provenance: P,
    pub rows: Vec<ClimateRowV2>,
}

/// Read a standalone climate v2 file without a station, YAML, or sidecars.
///
/// # Errors
/// Rejects inconsistent schema, header, provenance, humidity, identities or span.
pub fn read_cli_parquet_v2(path: &Path) -> Result<ParquetReadbackV2, ParquetOutputError> {
    read_climate(path, false).map(|(daily, _)| daily)
}

/// Standalone continuous forcing and its provenance 5 envelope.
pub type StochasticParquetReadbackV2 = ParquetReadbackV2<StochasticProvenanceV5>;

/// Read continuous climate v2 without a station, runspec or sidecars.
///
/// # Errors
/// Rejects other families, inconsistent metadata, dates, weather precision,
/// recomputed RH, coverage or diagnostics.
pub fn read_stochastic_cli_parquet_v2(
    path: &Path,
) -> Result<StochasticParquetReadbackV2, ParquetOutputError> {
    read_climate(path, false).map(|(daily, _)| daily)
}

type ClimateData<P> = (ParquetReadbackV2<P>, Vec<[f64; 24]>);

pub(crate) fn read_climate<P: Envelope>(
    path: &Path,
    hourly: bool,
) -> Result<ClimateData<P>, ParquetOutputError> {
    let builder = ParquetRecordBatchReaderBuilder::try_new(File::open(path)?)?;
    let schema = if hourly {
        cli_parquet_schema_v3()
    } else {
        cli_parquet_schema_v2()
    };
    if builder.schema().fields() != schema.fields()
        || schema
            .metadata()
            .iter()
            .any(|(k, v)| builder.schema().metadata().get(k) != Some(v))
    {
        return Err(ParquetOutputError::Schema(
            "unexpected typed climate layout".into(),
        ));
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
    let provenance: P =
        serde_json::from_str(&required_footer_value(&entries, "cligen.provenance")?)
            .map_err(|e| Invalid(e.to_string()))?;
    if hourly != provenance.hourly_digest().is_some() || keys != provenance.keys(&header)? {
        return Err(Invalid(
            "noncanonical or inconsistent climate footer".into(),
        ));
    }
    validate_physical_policy(builder.metadata(), schema.fields().len())?;
    provenance.check_metadata(&header)?;
    let mut rows = Vec::new();
    let mut air = Vec::new();
    for batch in builder.build()? {
        let batch = batch?;
        decode(&batch, provenance.method(), &mut rows)?;
        if hourly {
            v3::append(&batch, &mut air)?;
        }
    }
    provenance.check_rows(&rows, &header)?;
    if let Some(digest) = provenance.hourly_digest() {
        v3::validate_air(&rows, &air, digest)?;
    }
    Ok((
        ParquetReadbackV2 {
            header,
            provenance,
            rows,
        },
        air,
    ))
}

fn validate_common<E: Serialize, D, O>(
    p: &ArtifactProvenanceV2<E, D, O>,
    station: &EffectiveStationV1,
    output: &EffectiveOutputV1,
) -> Result<(), ParquetOutputError> {
    provenance::validate_station(&p.station, station).map_err(|e| Invalid(e.to_string()))?;
    provenance::validate_output(output).map_err(|e| Invalid(e.to_string()))?;
    provenance::validate_lexical_path("station.lexical_path", &station.lexical_path)
        .map_err(|e| Invalid(e.to_string()))?;
    if p.source_authority != SourceAuthorityV1::cligen_5_32_3()
        || p.producer.name != "cligen-rs"
        || p.producer.repository != provenance::PRODUCER_REPOSITORY
        || p.producer.version.is_empty()
        || p.producer.implementation_revision.as_deref() == Some("")
        || p.effective_runspec_sha256 != sha256_hex(compact(&p.effective_runspec)?.as_bytes())
        || output.parquet_lexical_path.is_none()
    {
        return Err(Invalid("invalid climate lineage".into()));
    }
    Ok(())
}

fn validate_provenance(p: &ArtifactProvenanceV2) -> Result<(), ParquetOutputError> {
    let e = &p.effective_runspec;
    let s = &e.observed;
    s.validate().map_err(Invalid)?;
    validate_common(p, &e.station, &e.output)?;
    provenance::validate_hash("observed.input_sha256", &s.input_sha256)
        .map_err(|e| Invalid(e.to_string()))?;
    v3::validate_binding(p)?;
    let profile = match p.provenance_schema_version {
        6 => GenerationProfile::ObservedHourlyParquetV1,
        2 => GenerationProfile::ObservedParquetV1,
        4 => GenerationProfile::ObservedParquetWepppyK10V1,
        _ => return Err(Invalid("unsupported mapped provenance version".into())),
    };
    if e.generation_profile != profile.id()
        || p.artifact != ArtifactV2::mapped_parquet(p.provenance_schema_version == 6)
        || p.generation != e.generation()
        || e.mode != GenerationModeV1::Observed
        || p.observed_input.schema != s.schema
        || p.observed_input.input_sha256 != s.input_sha256
        || e.cligen_runspec != 1
        || !profile.matches_marker(&e.output.command_echo, e.qc_filter == QcPolicyV1::Off)
    {
        return Err(Invalid("inconsistent mapped climate provenance".into()));
    }
    Ok(())
}
fn validate_header(
    h: &ClimateHeaderV2,
    generation: &GenerationV2,
    output: &EffectiveOutputV1,
    span: (i32, i32),
    g: Geometry,
    station_id: &str,
    digest: &str,
) -> Result<(), ParquetOutputError> {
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
        || h.station_id != station_id
        || h.latitude_deg != g.latitude_deg
        || h.longitude_deg != g.longitude_deg
        || h.elevation_m != g.elevation_m
        || (h.begin_year, h.simulated_years) != span
        || h.command_echo != output.command_echo
        || u32::try_from(h.burn) != Ok(generation.burn_per_stream)
        || h.interpolation != runtime_interpolation(generation.interpolation)
        || digest != sha256_hex(compact(h)?.as_bytes())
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
#[derive(Default)]
struct Counts {
    observed: usize,
    wet: usize,
    printed: usize,
    cold: usize,
    warm: usize,
}

impl Counts {
    fn check_generated(&mut self, r: &ClimateRowV2) -> Result<(), ParquetOutputError> {
        let f = &r.fields;
        let (rh, [cold, warm]) = generated_rh(f.tmin_c, f.tmax_c, f.tdew_c).map_err(Invalid)?;
        if rh != r.humidity {
            return Err(Invalid(format!(
                "derived RH mismatch at day {}",
                f.sim_day_index
            )));
        }
        self.cold += usize::from(cold);
        self.warm += usize::from(warm);
        // F5.1 rounds the exact widened precipitation to nearest, ties to even.
        let tenths = (f.precip_mm * 10.).round_ties_even();
        if tenths > 9999. {
            return Err(Invalid("precipitation overflows F5.1".into()));
        }
        self.printed += usize::from(tenths > 0.);
        Ok(())
    }
}
fn validate_rows<E, D, O>(
    rows: &[ClimateRowV2],
    p: &ArtifactProvenanceV2<E, D, O>,
    h: &ClimateHeaderV2,
    selection: Option<&Selection>,
) -> Result<Counts, ParquetOutputError> {
    let mut date =
        NaiveDate::from_ymd_opt(h.begin_year, 1, 1).ok_or_else(|| Invalid("bad start".into()))?;
    let mut counts = Counts::default();
    for (i, r) in rows.iter().enumerate() {
        let f = &r.fields;
        if f.sim_day_index != i as i32 + 1
            || (f.year, f.month, f.day_of_month)
                != (date.year(), date.month() as i8, date.day() as i8)
            || f.generation_profile != p.generation.profile
            || f.run_id != p.effective_runspec_sha256
            || f.station_parameter_set_sha256 != p.station.parameter_set_sha256
        {
            return Err(Invalid(format!("identity or date mismatch at {date}")));
        }
        validate_numbers(f, selection)?;
        if selection.is_none() {
            counts.check_generated(r)?;
        }
        date = date
            .succ_opt()
            .ok_or_else(|| Invalid("date overflow".into()))?;
        counts.observed += usize::from(r.source_observed);
        counts.wet += usize::from(f.precip_mm > 0.);
    }
    validate_span_v2(rows.len(), date, h, &p.actual)?;
    Ok(counts)
}

fn validate_mapped_counts(
    rows: &[ClimateRowV2],
    p: &ArtifactProvenanceV2,
    counts: Counts,
) -> Result<(), ParquetOutputError> {
    let Counts { observed, wet, .. } = counts;
    let e = &p.effective_runspec;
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
    Ok(())
}
fn validate_span_v2(
    len: usize,
    end: NaiveDate,
    h: &ClimateHeaderV2,
    actual: &ActualOutputV1,
) -> Result<(), ParquetOutputError> {
    if !(1..=99999).contains(&h.begin_year)
        || h.begin_year.checked_add(h.simulated_years) != Some(end.year())
        || h.simulated_years < 1
        || end.year() > 100000
        || end.ordinal() != 1
        || actual.emitted_day_count != len as u64
        || actual.coverage != CoverageV1::CompleteRun
        || actual.first_date
            != Some(DateV1 {
                year: h.begin_year,
                month: 1,
                day: 1,
            })
        || actual.last_date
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
    selection: Option<&Selection>,
) -> Result<(), ParquetOutputError> {
    for (name, v) in f.numeric_values() {
        let generated = selection.is_none_or(|s| match name {
            "duration_h" | "time_to_peak_fraction" | "peak_intensity_ratio" => true,
            "solar_langley_day" => s.generated_solar,
            "wind_velocity_m_s" | "wind_direction_deg" => s.generated_wind,
            _ => false,
        });
        if !v.is_finite() || (generated && v != f64::from(v as f32)) {
            return Err(Invalid(format!("invalid {name}")));
        }
    }
    f.validate_weather_domain().map_err(Invalid)
}
