use crate::{check, Channels, EncodedDay, Error, Field, Kind, Result, Samples};
use arrow_array::*;
use chrono::{Datelike, NaiveDate};
use parquet::arrow::arrow_reader::ArrowReaderMetadata;
use std::{
    io::{Read, Seek},
    ops::Range,
    sync::Mutex,
};

mod meta;
mod pages;
mod rows;
pub use meta::{Metadata, Methods, Source, Station};
pub use rows::{Controls, Daily, Flags, Hour};

pub const SCHEMA: &str = "cligen-observed-hourly-v1";
pub const PROFILE: &str = "q8-fixed24-v1";
#[derive(Debug, Copy, Clone)]
pub struct Limits {
    pub footer_bytes: usize,
    pub page_bytes: usize,
    pub year_bytes: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            footer_bytes: 8 << 20,
            page_bytes: 2 << 20,
            year_bytes: 16 << 20,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    Include,
    Skip,
}
/// Daily channels select the matching reference columns. Direction selects its mask.
pub type DailyFields = Channels;
impl Channels {
    pub const PRECIP_TOTAL: Self = Self::PRECIP;
}

trait Input: Read + Seek + Send {}
impl<T: Read + Seek + Send> Input for T {}
struct Year {
    start: i32,
    end: i32,
}
pub struct StationReader {
    input: Mutex<Box<dyn Input>>,
    footer_start: u64,
    arrow: ArrowReaderMetadata,
    limits: Limits,
    meta: Metadata,
    years: Vec<Year>,
}
fn format(e: impl ToString) -> Error {
    Error::new(Kind::Format, "parquet", e)
}
fn io(e: impl ToString) -> Error {
    Error::new(Kind::Io, "input", e)
}
fn limit(ok: bool, field: &'static str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Error::new(Kind::Limit, field, "size limit"))
    }
}
fn contextual(mut e: Error, station: &str, date: Option<i32>) -> Error {
    e.station = Some(station.into());
    e.date = date;
    e
}
#[derive(Clone, Copy)]
struct Query {
    fields: Channels,
    quality: Quality,
    hourly: bool,
}
impl StationReader {
    /// Open an owned file or Cursor over bytes. Keep the input immutable.
    pub fn open(input: impl Read + Seek + Send + 'static, limits: Limits) -> Result<Self> {
        Self::load(Box::new(input), limits, false)
    }
    /// Explicit compatibility with the frozen bounded-linear QP1 experiment only.
    pub fn open_qp1(input: impl Read + Seek + Send + 'static, limits: Limits) -> Result<Self> {
        Self::load(Box::new(input), limits, true)
    }
    pub fn metadata(&self) -> &Metadata {
        &self.meta
    }
    fn groups(
        &self,
        range: Range<i64>,
        q: Query,
    ) -> impl Iterator<Item = Result<(i32, RecordBatch)>> + '_ {
        let mut indices = self.years.iter().enumerate().filter(move |(_, y)| {
            range.start < range.end
                && i64::from(y.start) < range.end
                && i64::from(y.end) > range.start
        });
        let mut done = false;
        std::iter::from_fn(move || {
            if done {
                return None;
            }
            let (i, y) = indices.next()?;
            let result = self
                .batch(i, q)
                .map(|b| (y.start, b))
                .map_err(|e| contextual(e, &self.meta.station.station, None));
            done = result.is_err();
            Some(result)
        })
    }
    /// Raw projected local years, including dependencies. Use days or hours
    /// for checked weather. Boundary years include rows outside the request.
    pub fn year_batches(
        &self,
        days: Range<i32>,
        fields: Channels,
        quality: Quality,
        hourly: bool,
    ) -> impl Iterator<Item = Result<RecordBatch>> + '_ {
        self.groups(
            i64::from(days.start)..i64::from(days.end),
            Query {
                fields,
                quality,
                hourly,
            },
        )
        .map(|v| v.map(|(_, b)| b))
    }
    /// Local epoch days, half-open. Daily scans never fetch hourly payloads.
    pub fn days(
        &self,
        days: Range<i32>,
        fields: DailyFields,
    ) -> impl Iterator<Item = Result<Daily>> + '_ {
        self.daily(days, fields, Quality::Skip)
    }
    pub fn daily(
        &self,
        days: Range<i32>,
        fields: DailyFields,
        quality: Quality,
    ) -> impl Iterator<Item = Result<Daily>> + '_ {
        let q = Query {
            fields,
            quality,
            hourly: false,
        };
        self.scan(
            i64::from(days.start)..i64::from(days.end),
            q,
            move |r, out| {
                if days.contains(&r.date) {
                    out.push(r.daily(q)?)
                }
                Ok(())
            },
        )
    }
    /// Integer UTC interval starts since 1970-01-01, half-open.
    pub fn hours(
        &self,
        utc: Range<i64>,
        fields: Channels,
        quality: Quality,
    ) -> impl Iterator<Item = Result<Hour>> + '_ {
        let st = &self.meta.station;
        let start = utc.start.max(st.first_utc_hour);
        let end = utc.end.min(st.end_utc_hour);
        let days = if start < end {
            (start + st.offset_hours).div_euclid(24)..(end - 1 + st.offset_hours).div_euclid(24) + 1
        } else {
            0..0
        };
        let q = Query {
            fields,
            quality,
            hourly: true,
        };
        self.scan(days, q, move |r, out| r.hours(q, &utc, out))
    }
    fn scan<'a, T: 'a>(
        &'a self,
        days: Range<i64>,
        q: Query,
        mut read: impl FnMut(&rows::Row<'_>, &mut Vec<T>) -> Result<()> + 'a,
    ) -> impl Iterator<Item = Result<T>> + 'a {
        let mut groups = self.groups(days.clone(), q);
        let mut pending = Vec::new().into_iter();
        let mut done = false;
        std::iter::from_fn(move || loop {
            if done {
                return None;
            }
            if let Some(x) = pending.next() {
                return Some(Ok(x));
            }
            pending = Vec::new().into_iter();
            let result = groups.next()?.and_then(|(first, b)| {
                let mut out = Vec::new();
                for i in 0..b.num_rows() {
                    let date = first + i as i32;
                    let row = rows::Row {
                        b: &b,
                        i,
                        date,
                        st: &self.meta.station,
                    };
                    row.identity()
                        .and_then(|()| {
                            if days.contains(&i64::from(date)) {
                                read(&row, &mut out)
                            } else {
                                Ok(())
                            }
                        })
                        .map_err(|e| contextual(e, &self.meta.station.station, Some(date)))?;
                }
                Ok(out)
            });
            match result {
                Ok(out) => pending = out.into_iter(),
                Err(e) => {
                    done = true;
                    return Some(Err(e));
                }
            }
        })
    }
    /// Check every day, reference, code, mask, control and quality stream.
    pub fn verify(&self) -> Result<u64> {
        let st = &self.meta.station;
        let q = Query {
            fields: Channels::ALL,
            quality: Quality::Include,
            hourly: true,
        };
        let hours = self
            .scan(i64::MIN..i64::MAX, q, |r, out| {
                let (d, _, _) = r.checked(q)?;
                out.push(u64::from(d.valid_hours.count_ones()));
                Ok(())
            })
            .try_fold(0u64, |n, v| v.map(|x| n + x))?;
        check(
            hours == (st.end_utc_hour - st.first_utc_hour) as u64,
            "date",
            "count",
        )?;
        Ok(hours)
    }
}
