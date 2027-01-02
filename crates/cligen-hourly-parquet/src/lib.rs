//! Checked CLIGEN Q8 station weather. Disable default features for just the day codec.
//! Hour indices are local standard interval starts. Missing direction and excluded
//! slots are represented by masks, never by a weather sentinel.
#![forbid(unsafe_code)]

mod codec;
pub use codec::{EncodedDay, Samples};
#[cfg(feature = "parquet")]
mod reader;
#[cfg(feature = "parquet")]
pub use reader::*;

use std::ops::BitOr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Field {
    Air,
    Humidity,
    Dew,
    Precip,
    Speed,
    Solar,
    Direction,
}
impl Field {
    pub const ALL: [Self; 7] = [
        Self::Air,
        Self::Humidity,
        Self::Dew,
        Self::Precip,
        Self::Speed,
        Self::Solar,
        Self::Direction,
    ];
    pub const fn bit(self) -> u8 {
        1 << self as usize
    }
    pub const fn column(self) -> &'static str {
        [
            "temp_q8",
            "rh_q8",
            "dew_q8",
            "precip_q8",
            "speed_q8",
            "solar_q8",
            "direction_q8",
        ][self as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Channels(u8);
impl Channels {
    pub const AIR: Self = Self(1);
    pub const RH: Self = Self(2);
    pub const DEW: Self = Self(4);
    pub const PRECIP: Self = Self(8);
    pub const SPEED: Self = Self(16);
    pub const SOLAR: Self = Self(32);
    pub const DIRECTION: Self = Self(64);
    pub const WIND: Self = Self(80);
    pub const ALL: Self = Self(127);
    pub fn has(self, field: Field) -> bool {
        self.0 & field.bit() != 0
    }
    pub(crate) fn dependencies(self) -> Self {
        if self.has(Field::Dew) {
            self | Self::AIR
        } else {
            self
        }
    }
}
impl BitOr for Channels {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Format,
    Unsupported,
    Limit,
    Io,
    Invalid,
}
#[derive(Debug)]
pub struct Error {
    pub kind: Kind,
    pub station: Option<String>,
    /// Local days since 1970-01-01.
    pub date: Option<i32>,
    pub field: &'static str,
    pub detail: String,
}
impl Error {
    fn new(kind: Kind, field: &'static str, detail: impl ToString) -> Self {
        Self {
            kind,
            field,
            detail: detail.to_string(),
            station: None,
            date: None,
        }
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:?} {:?} {} {}",
            self.station, self.date, self.field, self.detail
        )
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;
fn check(ok: bool, field: &'static str, reason: &'static str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Error::new(Kind::Invalid, field, reason))
    }
}
