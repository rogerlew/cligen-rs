//! Observed climate v2 and v3. Keep generator and mapped precision separate until
//! the single text projection. See SPEC-OBSERVED-PARQUET.
use super::*;
use crate::modes::DailyRow;
use crate::observed_parquet::{Geometry, Location, Pair, Selection, Weather};
use crate::output::LegacyCliHeader;
use crate::provenance::{
    sha256_hex, ArtifactOriginV1, CalendarV1, MediaTypeV1, PrecipitationRepresentationV1,
    ProducerV1, SourceAuthorityV1,
};
use chrono::Datelike;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClimateHeaderV2 {
    pub version: f64,
    pub isim: i32,
    pub itemp: i32,
    pub igcode: i32,
    pub station_id: String,
    pub latitude_deg: f64,
    pub longitude_deg: f64,
    pub elevation_m: f64,
    pub observed_years: i32,
    pub begin_year: i32,
    pub simulated_years: i32,
    pub burn: i32,
    pub interpolation: i32,
    pub command_echo: String,
    pub monthly_tmax_c: [f64; 12],
    pub monthly_tmin_c: [f64; 12],
    pub monthly_solar_langley_per_day: [f64; 12],
    pub monthly_precip_mm: [f64; 12],
}
impl ClimateHeaderV2 {
    pub(super) fn project(
        h: &mut LegacyCliHeader,
        location: Location,
    ) -> Result<(Geometry, Self), RunspecError> {
        let donor = Geometry {
            latitude_deg: h.latitude_deg.into(),
            longitude_deg: h.longitude_deg.into(),
            elevation_m: h.elevation_m.into(),
        };

        let g = match location {
            Location::Station(_) => donor,
            Location::Target(g) => g,
        };
        let elevation = g.elevation_m.round();

        h.latitude_deg = g.latitude_deg as f32;
        h.longitude_deg = g.longitude_deg as f32;
        h.elevation_m = elevation as i32;
        let arrays = [
            h.monthly_tmax_c,
            h.monthly_tmin_c,
            h.monthly_solar_langley_per_day,
            h.monthly_precip_mm,
        ];
        if !arrays.iter().flatten().all(|x| x.is_finite()) {
            return Err(invalid("station", "nonfinite monthly header"));
        }
        Ok((
            donor,
            Self {
                version: h.version.into(),
                isim: h.isim,
                itemp: h.itemp,
                igcode: h.igcode,
                station_id: h.station_id.clone(),
                latitude_deg: g.latitude_deg,
                longitude_deg: g.longitude_deg,
                elevation_m: g.elevation_m,
                observed_years: h.observed_years,
                begin_year: h.begin_year,
                simulated_years: h.simulated_years,
                burn: h.burn,
                interpolation: h.interpolation,
                command_echo: h.command_echo.clone(),
                monthly_tmax_c: h.monthly_tmax_c.map(f64::from),
                monthly_tmin_c: h.monthly_tmin_c.map(f64::from),
                monthly_solar_langley_per_day: h.monthly_solar_langley_per_day.map(f64::from),
                monthly_precip_mm: h.monthly_precip_mm.map(f64::from),
            },
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectiveRunspecV2 {
    pub cligen_runspec: u32,
    pub station: EffectiveStationV1,
    pub mode: GenerationModeV1,
    pub begin_year: i32,
    pub years: i32,
    pub interpolation: InterpolationV1,
    pub burn: u32,
    pub generation_profile: String,
    pub qc_filter: QcPolicyV1,
    pub observed: Selection,
    pub output: EffectiveOutputV1,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hourly: Option<HourlySelection>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationV2 {
    pub profile: String,
    pub qc_policy: QcPolicyV1,
    pub mode: GenerationModeV1,
    pub interpolation: InterpolationV1,
    pub rng_scheme: RngSchemeV1,
    pub burn_per_stream: u32,
}
impl EffectiveRunspecV2 {
    pub(crate) fn generation(&self) -> GenerationV2 {
        GenerationV2 {
            profile: self.generation_profile.clone(),
            qc_policy: self.qc_filter,
            mode: self.mode,
            interpolation: self.interpolation,
            rng_scheme: if self.generation_profile
                == GenerationProfile::ObservedParquetWepppyK10V1.id()
            {
                RngSchemeV1::WepppyK10V1
            } else {
                RngSchemeV1::CligenRandn5323
            },
            burn_per_stream: self.burn,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiagnosticsV2 {
    pub station_id: String,
    pub station_location: Geometry,
    pub observed_days: usize,
    pub masked_days: usize,
    pub saturated_at_tmin: usize,
    pub saturated_at_tmax: usize,
    pub typed_wet_days: usize,
    pub text_wet_days: usize,
    pub climate_header_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hourly_air_sha256: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactV2 {
    pub output_schema: SchemaIdentityV1,
    pub media_type: MediaTypeV1,
    pub calendar: CalendarV1,
    pub precipitation_representation: PrecipitationRepresentationV1,
    pub numeric_origin: String,
    pub content_sha256: Option<String>,
}
impl ArtifactV2 {
    pub(crate) fn mapped_parquet(hourly: bool) -> Self {
        let mut artifact = Self::new(None);
        if hourly {
            artifact.output_schema.version = "3".into();
        }
        artifact
    }
    pub(crate) fn new(text: Option<&str>) -> Self {
        let (output_schema, media_type) = if text.is_some() {
            (SchemaIdentityV1::cli_text(), MediaTypeV1::CliText)
        } else {
            (
                SchemaIdentityV1 {
                    id: parquet_output::CLI_PARQUET_SCHEMA_ID.into(),
                    version: "2".into(),
                },
                MediaTypeV1::Parquet,
            )
        };
        Self {
            output_schema,
            media_type,
            calendar: CalendarV1::ProlepticGregorian,
            precipitation_representation: PrecipitationRepresentationV1::Parametric,
            numeric_origin: "observed_f64_generated_f32".into(),
            content_sha256: text.map(|s| sha256_hex(s.as_bytes())),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactProvenanceV2<E = EffectiveRunspecV2, D = DiagnosticsV2, O = ObservedInputV1> {
    pub provenance_schema_version: u32,
    pub producer: ProducerV1,
    pub origin: ArtifactOriginV1,
    pub source_authority: SourceAuthorityV1,
    pub station: StationProvenanceV1,
    pub generation: GenerationV2,
    pub effective_runspec: E,
    pub effective_runspec_sha256: String,
    pub observed_input: O,
    pub actual: ActualOutputV1,
    pub diagnostics: D,
    pub artifact: ArtifactV2,
}

/// The shared 17-field layout has v2 precision semantics. The enum encodes
/// exactly one active humidity pair, including the hourly method.
#[derive(Clone, Debug, PartialEq)]
pub struct ClimateRowV2 {
    pub fields: ClimateRowV1,
    pub humidity: Pair,
    pub source_observed: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct GeneratedClimateV2<P = ArtifactProvenanceV2> {
    pub legacy_cli: String,
    pub header: ClimateHeaderV2,
    pub rows: Vec<ClimateRowV2>,
    /// Text provenance. The embedded copy has its own artifact descriptor.
    pub provenance: P,
    pub process: quality::report::ProcessMetrics,
}

fn assemble(
    day: &Weather,
    r: &mut DailyRow,
    index: usize,
    run_id: &str,
    profile: &str,
    station_id: &str,
) -> Result<ClimateRowV2, RunspecError> {
    if (r.iyear, r.mo, r.jd)
        != (
            day.date.year(),
            day.date.month() as i32,
            day.date.day() as i32,
        )
    {
        return Err(invalid("observed.date", "generator date mismatch"));
    }
    let (speed, direction) = day.wind.unwrap_or((r.wv.into(), r.th.into()));
    let solar = day.solar.unwrap_or(r.radg.into());
    let fields = ClimateRowV1 {
        run_id: run_id.to_owned(),
        generation_profile: profile.into(),
        station_parameter_set_sha256: station_id.to_owned(),
        sim_day_index: index as i32 + 1,
        year: r.iyear,
        month: r.mo as i8,
        day_of_month: r.jd as i8,
        precip_mm: day.precip,
        duration_h: r.dur.into(),
        time_to_peak_fraction: r.tpr.into(),
        peak_intensity_ratio: r.xmav.into(),
        tmax_c: day.tmax,
        tmin_c: day.tmin,
        solar_langley_day: solar,
        wind_velocity_m_s: speed,
        wind_direction_deg: direction,
        tdew_c: day.tdew,
    };
    r.xr = day.precip as f32;
    r.tmxg = day.tmax as f32;
    r.tmng = day.tmin as f32;
    r.tdp = day.tdew as f32;
    r.radg = solar as f32;
    r.wv = speed as f32;
    r.th = direction as f32;
    if ![
        r.xr, r.tmxg, r.tmng, r.tdp, r.radg, r.wv, r.th, r.dur, r.tpr, r.xmav,
    ]
    .iter()
    .all(|x| x.is_finite())
    {
        return Err(invalid(
            "output.cli",
            &format!("nonfinite text projection on {}", day.date),
        ));
    }
    Ok(ClimateRowV2 {
        fields,
        humidity: day.humidity,
        source_observed: day.observed,
    })
}

pub(super) fn json_bytes(value: &impl Serialize) -> Result<Vec<u8>, RunspecError> {
    serde_json::to_vec(value).map_err(|e| invalid("serialization", &e.to_string()))
}

impl PreparedRun {
    fn effective_v2(&self, series: &Series) -> EffectiveRunspecV2 {
        let controls = &self.effective_runspec;
        EffectiveRunspecV2 {
            cligen_runspec: controls.cligen_runspec,
            station: controls.station.clone(),
            mode: controls.mode,
            begin_year: series.begin_year,
            years: series.years,
            interpolation: controls.interpolation,
            burn: self.burn,
            generation_profile: self.generation_profile.id().into(),
            qc_filter: controls.qc_filter.expect("mapped profile has QC"),
            observed: series.selection.clone(),
            output: controls.output.clone(),
            hourly: self.hourly.as_ref().map(|h| HourlySelection {
                mapping: h.mapping.clone(),
                input_sha256: h.input_sha256.clone(),
                seed_set: HourlySelection::SEED_SET.into(),
            }),
        }
    }

    /// Generate observed typed rows, text and header in one pass without writing.
    ///
    /// # Errors
    /// Rejects other profiles, generation failures and unprintable projections.
    pub fn generate_climate_v2(&self) -> Result<GeneratedClimateV2, RunspecError> {
        if self.hourly.is_some() {
            return Err(invalid(
                "generation_profile",
                "hourly weather requires climate v3",
            ));
        }
        self.generate_projection().map(|(climate, _)| climate)
    }

    pub(super) fn generate_projection(
        &self,
    ) -> Result<(GeneratedClimateV2, quality::intake::CliTable), RunspecError> {
        let Input::Mapped(series) = &self.observed else {
            return Err(invalid("generation_profile", "v2 requires mapped weather"));
        };
        let mut generated = self.generate_output()?;
        let effective_runspec = self.effective_v2(series);
        let id = sha256_hex(&json_bytes(&effective_runspec)?);
        let (station_location, header) = ClimateHeaderV2::project(
            generated.header.as_mut().expect("observed header"),
            series.selection.location,
        )?;
        if generated.rows.len() != series.days.len() {
            return Err(invalid("observed", "incomplete generated span"));
        }
        let rows = series
            .days
            .iter()
            .zip(&mut generated.rows)
            .enumerate()
            .map(|(i, (day, r))| {
                assemble(
                    day,
                    r,
                    i,
                    &id,
                    &effective_runspec.generation_profile,
                    &self.station_provenance.parameter_set_sha256,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let (legacy_cli, table) =
            text_projection(generated.render_with(crate::output::write_observed_row))?;
        let observed_days = rows.iter().filter(|r| r.source_observed).count();
        let diagnostics = DiagnosticsV2 {
            station_id: header.station_id.clone(),
            station_location,
            observed_days,
            masked_days: rows.len() - observed_days,
            saturated_at_tmin: series.saturated_at_tmin,
            saturated_at_tmax: series.saturated_at_tmax,
            typed_wet_days: rows.iter().filter(|r| r.fields.precip_mm > 0.).count(),
            text_wet_days: table.rows.iter().filter(|r| r.is_wet()).count(),
            climate_header_sha256: sha256_hex(&json_bytes(&header)?),
            hourly_air_sha256: self.hourly.as_ref().map(|h| hourly_digest(&h.air)),
        };
        let provenance = ArtifactProvenanceV2 {
            provenance_schema_version: if self.hourly.is_some() {
                6
            } else if self.generation_profile.burns_k10() {
                4
            } else {
                2
            },
            producer: ProducerV1::cligen_rs(None),
            origin: ArtifactOriginV1::Generated,
            source_authority: SourceAuthorityV1::cligen_5_32_3(),
            station: self.station_provenance.clone(),
            generation: effective_runspec.generation(),
            effective_runspec,
            effective_runspec_sha256: id,
            observed_input: self.observed_input.clone().expect("mapped observed input"),
            actual: self.actual_output(&generated),
            diagnostics,
            artifact: ArtifactV2::new(Some(&legacy_cli)),
        };
        Ok((
            GeneratedClimateV2 {
                legacy_cli,
                header,
                rows,
                provenance,
                process: generated.process,
            },
            table,
        ))
    }
}

pub(super) fn text_projection(
    legacy_cli: String,
) -> Result<(String, quality::intake::CliTable), RunspecError> {
    // Monthly F5.1 fields can overflow independently of the daily table.
    if legacy_cli
        .lines()
        .skip(5)
        .take(8)
        .any(|line| line.contains('*'))
    {
        return Err(invalid("output.cli", "monthly header overflow"));
    }
    let table = quality::intake::parse_cli_table(&legacy_cli)
        .map_err(|e| RunspecError::Quality(QualityError::Cli(e)))?;
    Ok((legacy_cli, table))
}

/// Source and interpretation of the one hourly file in provenance 6.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HourlySelection {
    #[serde(flatten)]
    pub mapping: hourly::Mapping,
    pub input_sha256: String,
    pub seed_set: String,
}

impl HourlySelection {
    pub(crate) const SEED_SET: &'static str = "cligen_5_32_3_block_data";
}

pub(crate) fn hourly_digest(air: &[[f64; 24]]) -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    for value in air.as_flattened() {
        hash.update(value.to_le_bytes());
    }
    format!("{:x}", hash.finalize())
}

/// Daily projection with parallel local-standard hourly temperatures.
pub struct GeneratedClimateV3 {
    pub daily: GeneratedClimateV2,
    pub hourly_air_c: Vec<[f64; 24]>,
}
impl PreparedRun {
    /// Generate daily climate and 24 Celsius values per day without publication.
    ///
    /// # Errors
    /// Rejects profiles without hourly air and unprintable daily projections.
    pub fn generate_climate_v3(&self) -> Result<GeneratedClimateV3, RunspecError> {
        let h = self
            .hourly
            .as_ref()
            .ok_or_else(|| invalid("generation_profile", "v3 requires hourly air"))?;
        Ok(GeneratedClimateV3 {
            daily: self.generate_projection()?.0,
            hourly_air_c: h.air.clone(),
        })
    }
}
