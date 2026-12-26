//! Single-file observed input (SPEC-OBSERVED-PARQUET). No producer registry.
//! Mapping and source values are resolved before generator initialization.
pub(crate) mod hourly;
mod humidity;
mod reader;
mod temperature;
use crate::provenance::SchemaIdentityV1;
use chrono::NaiveDate;
pub(crate) use humidity::generated_rh;
pub use humidity::Pair;
pub(crate) use reader::read;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Geometry {
    pub latitude_deg: f64,
    pub longitude_deg: f64,
    pub elevation_m: f64,
}
impl Geometry {
    pub(crate) fn validate(self) -> Result<(), String> {
        if !(-90.0..=90.0).contains(&self.latitude_deg)
            || !(-180.0..=180.0).contains(&self.longitude_deg)
            || !self.elevation_m.is_finite()
        {
            return Err("invalid WGS84 location or elevation".into());
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Location {
    Station(Station),
    Target(Geometry),
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Station {
    Station,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Calendar {
    GregorianV1,
    MaskedGregorianV1,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    MelodistH4V1,
    DailyTdewV1,
    DailyVpV1,
    LinearVpdV1,
}

// Declaration order is the canonical effective-runspec order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Date,
    SourceObserved,
    PrecipMm,
    TminC,
    TmaxC,
    TdewC,
    RhminPct,
    RhmaxPct,
    VpPa,
    VpdminPa,
    VpdmaxPa,
    SolarLangleyDay,
    WindVelocityMS,
    WindDirectionDeg,
}
use Role::*;
impl Role {
    fn units(self) -> &'static [&'static str] {
        match self {
            Date => &["date"],
            SourceObserved => &["boolean"],
            PrecipMm => &["mm"],
            TminC | TmaxC | TdewC => &["degC", "K", "degF"],
            RhminPct | RhmaxPct => &["percent", "fraction"],
            VpPa | VpdminPa | VpdmaxPa => &["Pa", "hPa", "kPa"],
            SolarLangleyDay => &["langley/day", "MJ/m2/day", "J/m2/day"],
            WindVelocityMS => &["m/s"],
            WindDirectionDeg => &["degree"],
        }
    }
}
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Binding {
    Canonical(String),
    Explicit { column: String, unit: String },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mapping {
    pub parquet: String,
    pub(crate) hourly: Option<hourly::Mapping>,
    source: String,
    calendar: Calendar,
    location: Location,
    humidity: Method,
    columns: BTreeMap<Role, Binding>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Column {
    pub role: Role,
    pub column: String,
    pub unit: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub schema: SchemaIdentityV1,
    pub lexical_path: String,
    pub input_sha256: String,
    pub source: String,
    pub calendar: Calendar,
    pub location: Location,
    pub humidity: Method,
    pub scalar_origin: String,
    pub humidity_method: String,
    pub columns: Vec<Column>,
    pub generated_solar: bool,
    pub generated_wind: bool,
}

fn validate_file(path: &str, source: &str) -> Result<(), String> {
    if !path.ends_with(".parquet")
        || path.contains(['*', '?', '[', ']', '{', '}', '\r', '\n', '\0'])
    {
        return Err("expected one literal .parquet file".into());
    }
    if source.is_empty() {
        return Err("empty source".into());
    }
    Ok(())
}

impl Mapping {
    pub(crate) fn resolve(&self, input_sha256: String) -> Result<Selection, String> {
        validate_file(&self.parquet, &self.source)?;
        if let Location::Target(g) = self.location {
            g.validate()?;
            if !(i32::MIN as f64..=i32::MAX as f64).contains(&g.elevation_m.round()) {
                return Err("elevation overflows integer text header".into());
            }
        }
        let has = |role| self.columns.contains_key(&role);
        for role in [Date, PrecipMm, TminC, TmaxC] {
            if !has(role) {
                return Err(format!("missing {role:?}"));
            }
        }
        if has(SourceObserved) != (self.calendar == Calendar::MaskedGregorianV1)
            || has(WindVelocityMS) != has(WindDirectionDeg)
        {
            return Err("calendar mask or wind bindings incomplete or inconsistent".into());
        }
        let (scalar, method) = self.humidity_bindings()?;
        let mut names = HashSet::new();
        let mut columns = Vec::new();
        for (&role, binding) in &self.columns {
            let (column, unit) = match binding {
                Binding::Canonical(name) => (name, role.units()[0]),
                Binding::Explicit { column, unit }
                    if !matches!(role, Date | SourceObserved)
                        && role.units().contains(&unit.as_str()) =>
                {
                    (column, unit.as_str())
                }
                _ => return Err(format!("invalid unit for {role:?}")),
            };
            if column.is_empty() || !names.insert(column) {
                return Err(format!("empty or duplicate column {column:?} for {role:?}"));
            }
            columns.push(Column {
                role,
                column: column.clone(),
                unit: unit.to_owned(),
            });
        }
        Ok(Selection {
            schema: SchemaIdentityV1 {
                id: "org.openwepp.cligen.observed.parquet".into(),
                version: "1".into(),
            },
            lexical_path: self.parquet.clone(),
            input_sha256,
            source: self.source.clone(),
            calendar: self.calendar,
            location: self.location,
            humidity: self.humidity,
            scalar_origin: scalar.into(),
            humidity_method: method.into(),
            columns,
            generated_solar: !has(SolarLangleyDay),
            generated_wind: !has(WindVelocityMS),
        })
    }
    fn humidity_bindings(&self) -> Result<(&'static str, &'static str), String> {
        let mapped = [TdewC, RhminPct, RhmaxPct, VpPa, VpdminPa, VpdmaxPa]
            .map(|r| self.columns.contains_key(&r));
        let h4 = "melodist_h4_v1";
        match (self.humidity, mapped) {
            (Method::MelodistH4V1, [td, true, true, false, false, false]) => {
                Ok((if td { "mapped_td" } else { "rh_midpoint" }, h4))
            }
            (Method::LinearVpdV1, [td, false, false, false, true, true]) => Ok((
                if td { "mapped_td" } else { "vpd_endpoint_mean" },
                "linear_vpd_v1",
            )),
            (Method::DailyTdewV1, [true, false, false, false, false, false]) => {
                Ok(("mapped_td", h4))
            }
            (Method::DailyVpV1, [false, false, false, true, false, false]) => Ok(("daily_vp", h4)),
            _ => Err("incomplete or mixed humidity bindings".into()),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Series {
    pub selection: Selection,
    pub days: Vec<Weather>,
    pub begin_year: i32,
    pub years: i32,
    pub saturated_at_tmin: usize,
    pub saturated_at_tmax: usize,
}
#[derive(Debug, Clone)]
pub(crate) struct Weather {
    pub date: NaiveDate,
    pub observed: bool,
    pub precip: f64,
    pub tmin: f64,
    pub tmax: f64,
    pub tdew: f64,
    pub solar: Option<f64>,
    pub wind: Option<(f64, f64)>,
    pub humidity: Pair,
    pub storm: [f32; 3],
}

impl Selection {
    // A standalone consumer cannot inspect the source. Re-resolve the declared
    // triples to verify their order, units, method and generated-field choices.
    pub(crate) fn validate(&self) -> Result<(), String> {
        let columns = self
            .columns
            .iter()
            .map(|c| {
                let binding = if matches!(c.role, Date | SourceObserved) {
                    Binding::Canonical(c.column.clone())
                } else {
                    Binding::Explicit {
                        column: c.column.clone(),
                        unit: c.unit.clone(),
                    }
                };
                (c.role, binding)
            })
            .collect();
        let mapping = Mapping {
            parquet: self.lexical_path.clone(),
            hourly: None,
            source: self.source.clone(),
            calendar: self.calendar,
            location: self.location,
            humidity: self.humidity,
            columns,
        };
        if mapping.resolve(self.input_sha256.clone())? != *self {
            return Err("inconsistent normalized weather selection".into());
        }
        Ok(())
    }
}
