use super::*;
use parquet::{
    arrow::arrow_reader::ArrowReaderOptions,
    file::metadata::{ParquetMetaData, ParquetMetaDataReader},
};
use serde::Deserialize;
use std::{io::SeekFrom, sync::Arc};
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Station {
    pub network: String,
    pub station: String,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub elevation_m: f64,
    pub offset_hours: i64,
    pub first_utc_hour: i64,
    pub end_utc_hour: i64,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Methods {
    pub air: String,
    pub moisture: String,
    pub rain: String,
    pub wind: String,
    pub solar: String,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub schema_id: String,
    pub release_id: String,
    pub database_sha256: String,
    pub encoder_revision: String,
    pub methods: Methods,
    pub input_manifest_sha256: Option<String>,
}
#[derive(Debug)]
pub struct Metadata {
    pub schema: String,
    pub profile: String,
    pub clock: String,
    pub station: Station,
    pub source: Source,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Channel {
    unit: String,
    encoding: String,
    mask: String,
    references: Vec<String>,
    quality_bit: u8,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Layout {
    temp_q8: Channel,
    rh_q8: Channel,
    dew_q8: Channel,
    precip_q8: Channel,
    speed_q8: Channel,
    solar_q8: Channel,
    direction_q8: Channel,
}
fn layout(s: &str) -> Result<()> {
    let l: Layout = serde_json::from_str(s).map_err(format)?;
    let refs: [&[&str]; 7] = [
        &["tmin_c", "tmax_c"],
        &[],
        &["temp_q8", "dewmin_c", "dewmax_c"],
        &["precip_total_mm"],
        &["wind_max_ms"],
        &["solar_mj_m2"],
        &[],
    ];
    for (i, c) in [
        l.temp_q8,
        l.rh_q8,
        l.dew_q8,
        l.precip_q8,
        l.speed_q8,
        l.solar_q8,
        l.direction_q8,
    ]
    .iter()
    .enumerate()
    {
        let key = Field::ALL[i].column();
        check(
            c.unit == ["degC", "%", "degC", "mm", "m/s", "J/m2", "degree"][i],
            key,
            "unit",
        )?;
        check(
            c.encoding
                == [
                    "signed8", "percent8", "bounded8", "mass8", "speed8", "mass8", "bearing8",
                ][i],
            key,
            "encoding",
        )?;
        check(c.mask == rows::MASKS[[0, 0, 0, 1, 0, 2, 3][i]], key, "mask")?;
        check(
            c.references == refs[i] && c.quality_bit == [0, 1, 2, 3, 4, 5, 4][i],
            key,
            "dependencies",
        )?;
    }
    Ok(())
}
fn metadata(p: &ParquetMetaData, qp1: bool) -> Result<Metadata> {
    let kv = p
        .file_metadata()
        .key_value_metadata()
        .ok_or_else(|| format("missing footer"))?;
    let get = |key: &'static str| -> Result<&str> {
        let mut v = kv.iter().filter(|v| v.key == key);
        let value = v
            .next()
            .and_then(|e| e.value.as_deref())
            .ok_or_else(|| Error::new(Kind::Format, key, "missing"))?;
        check(v.next().is_none(), key, "duplicate")?;
        Ok(value)
    };
    let schema = get("cligen.schema")?;
    let profile = get("cligen.profile")?;
    let clock = get("cligen.clock")?;
    let pair = if qp1 {
        ("qp1-research", "bounded-linear")
    } else {
        (SCHEMA, PROFILE)
    };
    if (schema, profile) != pair || clock != "fixed-offset-start-v1" {
        return Err(Error::new(
            Kind::Unsupported,
            "cligen.profile",
            format!("{schema} {profile} {clock}"),
        ));
    }
    let station: Station = serde_json::from_str(get("cligen.station")?).map_err(format)?;
    let source: Source = serde_json::from_str(get("cligen.source")?).map_err(format)?;
    layout(get("cligen.channels")?)?;
    validate(&station, &source, qp1).map_err(|e| contextual(e, &station.station, None))?;
    Ok(Metadata {
        station,
        source,
        schema: schema.into(),
        profile: profile.into(),
        clock: clock.into(),
    })
}
fn validate(st: &Station, s: &Source, qp1: bool) -> Result<()> {
    check(
        !st.station.is_empty() && !st.name.is_empty(),
        "station",
        "empty",
    )?;
    check(
        (-90.0..=90.).contains(&st.latitude) && (-180.0..=180.).contains(&st.longitude),
        "station",
        "coordinates",
    )?;
    check(
        (-23..=23).contains(&st.offset_hours) && st.first_utc_hour < st.end_utc_hour,
        "station",
        "clock",
    )?;
    check(
        matches!(st.network.as_str(), "GHCN" | "SNOTEL"),
        "network",
        "unsupported",
    )?;
    let m = &s.methods;
    let ids = [
        &s.schema_id,
        &s.release_id,
        &s.encoder_revision,
        &m.air,
        &m.moisture,
        &m.rain,
        &m.solar,
        &m.wind,
    ];
    check(
        ids.iter().all(|id| !id.trim().is_empty()),
        "source",
        "empty ID",
    )?;
    let digest = |d: &str| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit());
    check(digest(&s.database_sha256), "source", "digest")?;
    if qp1 {
        check(
            s.encoder_revision == "qp1-research-1"
                && s.input_manifest_sha256.as_deref().is_some_and(digest),
            "source",
            "QP1 revision",
        )?;
    }
    Ok(())
}
fn local(hour: i64, offset: i64) -> Result<NaiveDate> {
    hour.checked_add(offset)
        .and_then(|h| i32::try_from(h.div_euclid(24)).ok())
        .and_then(NaiveDate::from_epoch_days)
        .ok_or_else(|| format("station date outside calendar"))
}
fn calendar(st: &Station, p: &ParquetMetaData) -> Result<Vec<Year>> {
    let first = local(st.first_utc_hour, st.offset_hours)?;
    let last = local(st.end_utc_hour - 1, st.offset_hours)?;
    check(
        p.num_row_groups() == (last.year() - first.year() + 1) as usize,
        "date",
        "year groups",
    )?;
    check(
        p.file_metadata().num_rows() == i64::from(last.to_epoch_days() - first.to_epoch_days() + 1),
        "date",
        "rows",
    )?;
    (first.year()..=last.year())
        .zip(p.row_groups())
        .map(|(year, g)| {
            let start = first
                .max(NaiveDate::from_ymd_opt(year, 1, 1).unwrap())
                .to_epoch_days();
            let end = last
                .min(NaiveDate::from_ymd_opt(year, 12, 31).unwrap())
                .to_epoch_days()
                + 1;
            check(
                g.num_rows() == i64::from(end - start),
                "date",
                "year length",
            )?;
            Ok(Year { start, end })
        })
        .collect()
}
fn footer(input: &mut dyn Input, limits: Limits) -> Result<(ParquetMetaData, u64)> {
    let mut head = [0; 4];
    input.rewind().map_err(io)?;
    input.read_exact(&mut head).map_err(io)?;
    let end = input.seek(SeekFrom::End(-8)).map_err(io)?;
    let mut tail = [0; 8];
    input.read_exact(&mut tail).map_err(io)?;
    check(&head == b"PAR1" && &tail[4..] == b"PAR1", "footer", "magic")?;
    let len = u32::from_le_bytes(tail[..4].try_into().unwrap()) as usize;
    limit(len <= limits.footer_bytes, "footer")?;
    let start = end
        .checked_sub(len as u64)
        .filter(|&x| x >= 4)
        .ok_or_else(|| format("footer offset"))?;
    input.seek(SeekFrom::Start(start)).map_err(io)?;
    let mut bytes = vec![0; len];
    input.read_exact(&mut bytes).map_err(io)?;
    Ok((
        ParquetMetaDataReader::decode_metadata(&bytes).map_err(format)?,
        start,
    ))
}
impl StationReader {
    pub(super) fn load(mut input: Box<dyn Input>, limits: Limits, qp1: bool) -> Result<Self> {
        let (p, footer_start) = footer(&mut *input, limits)?;
        let meta = metadata(&p, qp1)?;
        let years = calendar(&meta.station, &p)?;
        let arrow = ArrowReaderMetadata::try_new(
            Arc::new(p),
            ArrowReaderOptions::new().with_skip_arrow_metadata(true),
        )
        .map_err(format)?;
        rows::schema(&arrow).map_err(|e| contextual(e, &meta.station.station, None))?;
        Ok(Self {
            input: Mutex::new(input),
            footer_start,
            arrow,
            limits,
            meta,
            years,
        })
    }
}
