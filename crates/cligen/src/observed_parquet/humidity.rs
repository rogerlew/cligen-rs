//! Daily binary64 conversions. Hourly interpolation belongs to the phase consumer.
use super::{Method, Role::*};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pair {
    RhPct { min: f64, max: f64 },
    VpdPa { min: f64, max: f64 },
}
impl Pair {
    pub(crate) fn validate(self) -> Result<(), String> {
        let valid = match self {
            Self::RhPct { min, max } => min > 0. && min <= max && max <= 100.,
            Self::VpdPa { min, max } => min >= 0. && min <= max && max.is_finite(),
        };
        if valid {
            Ok(())
        } else {
            Err(format!("invalid humidity pair {self:?}"))
        }
    }
}

fn saturation(t: f64) -> Result<f64, String> {
    if t > -237.3 {
        let pressure = 611. * libm::exp(17.3 * t / (237.3 + t));
        if pressure.is_finite() && pressure > 0. {
            return Ok(pressure);
        }
    }
    Err(format!("invalid saturation pressure at {t} degC"))
}
fn dew(pressure: f64) -> Result<f64, String> {
    let l = libm::log(pressure / 611.);
    if l.is_finite() && l < 17.3 {
        Ok(237.3 * l / (17.3 - l))
    } else {
        Err(format!("invalid vapor pressure {pressure} Pa"))
    }
}

fn relative_humidity(a: f64, b: f64, vp: f64) -> Result<(Pair, [bool; 2]), String> {
    let (cold, warm) = (saturation(a)?, saturation(b)?);
    let exceeded = [vp > cold, vp > warm];
    let rh = |p: f64| -> Result<f64, String> {
        let raw = 100. * vp / p;
        if !raw.is_finite() {
            return Err("nonfinite derived RH".into());
        }
        Ok(raw.min(100.))
    };
    let pair = Pair::RhPct {
        min: rh(warm)?,
        max: rh(cold)?,
    };
    Ok((pair, exceeded))
}

/// Generated daily dew point in Celsius, with strict pre-cap exceedances.
pub(crate) fn generated_rh(tmin: f64, tmax: f64, td: f64) -> Result<(Pair, [bool; 2]), String> {
    if tmin > tmax {
        return Err("reversed daily temperature extrema".into());
    }
    let (pair, flags) = relative_humidity(tmin, tmax, saturation(td)?)?;
    pair.validate()?;
    Ok((pair, flags))
}

#[cfg(test)]
#[path = "generated_tests.rs"]
mod generated_tests;

pub(super) struct Daily {
    pub pair: Pair,
    pub td: f64,
    pub exceeded: [bool; 2],
}

pub(super) fn derive(method: Method, values: &[Option<f64>]) -> Result<Daily, String> {
    // Required roles and each value's finiteness were checked at intake.
    let get = |r: super::Role| values[r as usize].expect("required role");
    let (a, b) = (get(TminC), get(TmaxC));
    let scalar = values[TdewC as usize];
    let mut exceeded = [false; 2];
    let (pair, td) = match method {
        Method::MelodistH4V1 => {
            let (min, max) = (get(RhminPct), get(RhmaxPct));
            let td = match scalar {
                Some(td) => td,
                None => dew(saturation((a + b) / 2.)? * (min + max) / 200.)?,
            };
            (Pair::RhPct { min, max }, td)
        }
        Method::LinearVpdV1 => {
            let (min, max) = (get(VpdminPa), get(VpdmaxPa));
            let td = match scalar {
                Some(td) => td,
                None => {
                    let cold = saturation(a)? - min;
                    let warm = saturation(b)? - max;
                    if cold <= 0. || warm <= 0. {
                        return Err("nonpositive endpoint pressure for scalar TD".into());
                    }
                    dew((cold + warm) / 2.)?
                }
            };
            (Pair::VpdPa { min, max }, td)
        }
        Method::DailyTdewV1 | Method::DailyVpV1 => {
            let (td, vp) = match scalar {
                Some(td) => (td, saturation(td)?),
                None => (dew(get(VpPa))?, get(VpPa)),
            };
            let (pair, flags) = relative_humidity(a, b, vp)?;
            exceeded = flags;
            (pair, td)
        }
    };
    pair.validate()?;
    Ok(Daily { pair, td, exceeded })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn daily_high_and_low_saturation_and_pressure_domains() {
        let mut v = [None; WindDirectionDeg as usize + 1];
        v[TminC as usize] = Some(0.);
        v[TmaxC as usize] = Some(10.);
        for (td, low, high, exceeded) in [
            (-5., 34.2351079776, 68.9103829567, [false, false]),
            (2., 57.4091313056, 100., [true, false]),
            (11., 100., 100., [true, true]),
        ] {
            v[TdewC as usize] = Some(td);
            let daily = derive(Method::DailyTdewV1, &v).unwrap();
            assert_eq!(daily.td, td);
            assert_eq!(daily.exceeded, exceeded);
            let Pair::RhPct { min, max } = daily.pair else {
                panic!()
            };
            assert!((min - low).abs() < 5e-11 && (max - high).abs() < 5e-11);
        }
        v[TdewC as usize] = None;
        v[VpdminPa as usize] = Some(611.);
        v[VpdmaxPa as usize] = Some(701.);
        assert!(derive(Method::LinearVpdV1, &v).is_err());
        v[RhminPct as usize] = Some(30.);
        v[RhmaxPct as usize] = Some(90.);
        let midpoint = derive(Method::MelodistH4V1, &v).unwrap();
        assert!((saturation(midpoint.td).unwrap() - 523.8821715488).abs() < 5e-11);
        for (low, high) in [(0., 80.), (70., 50.), (99., 100.1)] {
            assert!(Pair::RhPct {
                min: low,
                max: high
            }
            .validate()
            .is_err());
        }
        for p in [0., -1., 1e30] {
            assert!(dew(p).is_err());
        }
        assert!(saturation(-237.3).is_err());
    }
}
