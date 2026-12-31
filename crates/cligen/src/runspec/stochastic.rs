//! Continuous climate v2. The generator finishes before RH is derived.
//! The order of the effective fields determines the run digest.
use super::climate::{json_bytes, text_projection};
use super::*;
use crate::observed_parquet::{generated_rh, Geometry, Location, Station};
use crate::provenance::{sha256_hex, ArtifactOriginV1, ProducerV1, SourceAuthorityV1};
use serde::Serialize;

/// Daily humidity identity for generated forcing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeneratedHumidity {
    pub scalar_origin: String,
    pub derivation: String,
    pub method: String,
}
impl GeneratedHumidity {
    pub(crate) fn daily_tdew() -> Self {
        Self {
            scalar_origin: "generated_tdew".into(),
            derivation: "daily_tdew_v1".into(),
            method: "melodist_h4_v1".into(),
        }
    }
}

/// Canonical continuous controls. Unit fields encode required JSON nulls.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StochasticEffectiveRunspec {
    pub cligen_runspec: u32,
    pub station: EffectiveStationV1,
    pub mode: GenerationModeV1,
    pub begin_year: i32,
    pub years: i32,
    pub interpolation: InterpolationV1,
    pub burn: u32,
    pub generation_profile: String,
    pub qc_filter: QcPolicyV1,
    pub observed: (),
    pub storm: (),
    pub output: EffectiveOutputV1,
    pub humidity: GeneratedHumidity,
}

impl StochasticEffectiveRunspec {
    pub(crate) fn generation(&self, profile: GenerationProfile) -> GenerationV2 {
        GenerationV2 {
            profile: profile.id().into(),
            qc_policy: self.qc_filter,
            mode: GenerationModeV1::Continuous,
            interpolation: self.interpolation,
            rng_scheme: provenance_rng(profile),
            burn_per_stream: self.burn,
        }
    }
}

/// Donor identity, generated coverage and strict pre-cap RH counts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StochasticDiagnostics {
    pub station_id: String,
    pub station_location: Geometry,
    pub station_observed_years: i32,
    pub generated_days: usize,
    pub observed_days: usize,
    pub saturated_at_tmin: usize,
    pub saturated_at_tmax: usize,
    pub typed_wet_days: usize,
    pub text_wet_days: usize,
    pub climate_header_sha256: String,
}

/// Provenance 5 has no observation input or mask accounting.
pub type StochasticProvenanceV5 =
    ArtifactProvenanceV2<StochasticEffectiveRunspec, StochasticDiagnostics, ()>;
/// Continuous typed weather, legacy projection, process and text provenance.
pub type GeneratedStochasticClimateV2 = GeneratedClimateV2<StochasticProvenanceV5>;

impl ArtifactV2 {
    pub(crate) fn stochastic(text: Option<&str>) -> Self {
        Self {
            numeric_origin: "generated_f32_derived_rh_f64".into(),
            ..Self::new(text)
        }
    }
}

impl PreparedRun {
    /// Generate continuous forcing with derived RH without publishing files.
    ///
    /// # Numerics
    /// All weather values widen exactly from f32. The RH pair is computed
    /// in binary64 using the same pinned daily conversion as mapped TD.
    ///
    /// # Errors
    /// Rejects other profiles, failed generation and invalid projections.
    pub fn generate_stochastic_climate_v2(
        &self,
    ) -> Result<GeneratedStochasticClimateV2, RunspecError> {
        self.stochastic_projection().map(|(c, _)| c)
    }

    fn stochastic_controls(&self) -> StochasticEffectiveRunspec {
        let e = &self.effective_runspec;
        StochasticEffectiveRunspec {
            cligen_runspec: e.cligen_runspec,
            station: e.station.clone(),
            mode: e.mode,
            begin_year: e.begin_year.expect("continuous start"),
            years: e.years.expect("continuous span"),
            interpolation: e.interpolation,
            burn: e.burn,
            generation_profile: self.generation_profile.id().into(),
            qc_filter: e.qc_filter.expect("RANDN QC"),
            observed: (),
            storm: (),
            output: e.output.clone(),
            humidity: GeneratedHumidity::daily_tdew(),
        }
    }

    pub(super) fn stochastic_projection(
        &self,
    ) -> Result<(GeneratedStochasticClimateV2, quality::intake::CliTable), RunspecError> {
        if !self.resolved_profile.is_stochastic_parquet() {
            return Err(invalid(
                "generation_profile",
                "requires continuous climate v2",
            ));
        }
        let mut generated = self.generate_output()?;
        let effective_runspec = self.stochastic_controls();
        let identity = ClimateIdentityV1 {
            run_id: sha256_hex(&json_bytes(&effective_runspec)?),
            generation_profile: effective_runspec.generation_profile.clone(),
            station_parameter_set_sha256: self.station_provenance.parameter_set_sha256.clone(),
        };
        let (station_location, header) = ClimateHeaderV2::project(
            generated.header.as_mut().expect("continuous header"),
            Location::Station(Station::Station),
        )?;
        let mut rows = Vec::with_capacity(generated.rows.len());
        let mut saturated_at_tmin = 0;
        let mut saturated_at_tmax = 0;
        let mut typed_wet_days = 0;
        for (i, day) in generated.rows.iter().enumerate() {
            // At most 99,999 complete years fit the text span.
            let fields = ClimateRowV1::project_daily(&identity, i as i32 + 1, day)
                .map_err(RunspecError::TypedOutput)?;
            // Widening is exact by construction. Reject nonfinite values
            // before they reach the legacy F edit descriptors.
            if let Some((name, _)) = fields
                .numeric_values()
                .into_iter()
                .find(|(_, v)| !v.is_finite())
            {
                return Err(RunspecError::TypedOutput(TypedOutputError::NonFinite {
                    name,
                }));
            }
            fields
                .validate_weather_domain()
                .map_err(|e| invalid("weather", &format!("day {}: {e}", i + 1)))?;
            let (humidity, [cold, warm]) =
                generated_rh(fields.tmin_c, fields.tmax_c, fields.tdew_c)
                    .map_err(|e| invalid("humidity", &format!("day {}: {e}", i + 1)))?;
            saturated_at_tmin += usize::from(cold);
            saturated_at_tmax += usize::from(warm);
            typed_wet_days += usize::from(fields.precip_mm > 0.);
            rows.push(ClimateRowV2 {
                fields,
                humidity,
                source_observed: false,
            });
        }
        let (legacy_cli, table) = text_projection(generated.render_cli())?;
        let diagnostics = StochasticDiagnostics {
            station_id: header.station_id.clone(),
            station_location,
            station_observed_years: header.observed_years,
            generated_days: rows.len(),
            observed_days: 0,
            saturated_at_tmin,
            saturated_at_tmax,
            typed_wet_days,
            text_wet_days: table.rows.iter().filter(|r| r.is_wet()).count(),
            climate_header_sha256: sha256_hex(&json_bytes(&header)?),
        };
        let provenance = StochasticProvenanceV5 {
            provenance_schema_version: 5,
            producer: ProducerV1::cligen_rs(None),
            origin: ArtifactOriginV1::Generated,
            source_authority: SourceAuthorityV1::cligen_5_32_3(),
            station: self.station_provenance.clone(),
            generation: effective_runspec.generation(self.generation_profile),
            effective_runspec,
            effective_runspec_sha256: identity.run_id,
            observed_input: (),
            actual: self.actual_output(&generated),
            diagnostics,
            artifact: ArtifactV2::stochastic(Some(&legacy_cli)),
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
