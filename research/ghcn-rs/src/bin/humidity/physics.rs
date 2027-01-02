//! Liquid-water Bolton approximation (kPa, °C) including below freezing.
pub(super) fn sat(t: f64) -> f64 {
    0.6112 * (17.67 * t / (243.5 + t)).exp()
}
pub(super) fn inverse(e: f64) -> f64 {
    if e <= 0. {
        return f64::NAN;
    }
    let z = (e / 0.6112).ln();
    243.5 * z / (17.67 - z)
}
pub(super) fn from_rh(t: f64, rh: f64) -> f64 {
    if rh == 100. {
        return t;
    }
    inverse(sat(t) * rh / 100.)
}
pub(super) fn humidity(t: f64, d: f64) -> f64 {
    (100. * sat(d) / sat(t)).clamp(0., 100.)
}
pub(super) fn anchor(t: f64, rh: f64, d: f64) -> f64 {
    if d.is_finite() && (!t.is_finite() || d <= t) {
        d
    } else if t.is_finite() && rh > 0. {
        from_rh(t, rh)
    } else {
        f64::NAN
    }
}
pub(super) struct State {
    pub t: f64,
    pub rh: f64,
    pub td: f64,
    pub e: f64,
    pub vpd: f64,
    pub flags: u32,
}
// Bit 0 estimated T, 1 estimated RH, 2 estimated Td, 3 latent Td,
// 4 derived from companion, 5 inconsistent observed inputs, 6 dry limit.
pub(super) fn resolve(obs: [f64; 3], air: f64, dew: f64, supported: bool) -> State {
    let [raw, r, d] = obs;
    let mut flags = u32::from(raw.is_nan())
        + 2 * u32::from(r.is_nan())
        + 4 * u32::from(d.is_nan())
        + 8 * u32::from(!supported);
    let t = if raw.is_finite() {
        raw
    } else if d.is_finite() && r > 0. {
        flags |= 16;
        inverse(100. * sat(d) / r).max(d)
    } else if d.is_finite() {
        air.max(d)
    } else {
        air
    };
    let td = if d.is_finite() {
        d
    } else if r > 0. {
        flags |= 16;
        from_rh(t, r).min(t)
    } else {
        dew.min(t)
    };
    let rh = if r.is_finite() {
        r
    } else {
        if d.is_finite() {
            flags |= 16;
        }
        humidity(t, td)
    };
    if d > t || (d.is_finite() && r.is_finite() && (rh - humidity(t, d)).abs() > 1.) {
        flags |= 32;
    }
    // A rounded 0% report cannot be inverted. Retain it and mark the
    // modeled finite dew point explicitly instead of evaluating log(0).
    if r == 0. {
        flags |= 64;
    }
    let e = sat(td);
    State {
        t,
        rh,
        td,
        e,
        vpd: (sat(t) - e).max(0.),
        flags,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn water_and_ice_range_round_trip() {
        assert_eq!(sat(0.), 0.6112);
        for t in [-40., -10., 0., 20., 45.] {
            for r in [1., 25., 99., 100.] {
                let d = from_rh(t, r);
                assert!(d <= t && (humidity(t, d) - r).abs() < 1e-9);
            }
        }
        assert!(from_rh(0., 0.).is_nan());
    }
    #[test]
    fn preserve_reports_and_bound_estimates() {
        let m = f64::NAN;
        let a = resolve([2., 80., 3.], -5., 0., true);
        assert_eq!((a.t, a.rh, a.td), (2., 80., 3.));
        assert_ne!(a.flags & 32, 0);
        let b = resolve([m, m, m], -4., 3., false);
        assert_eq!((b.t, b.rh, b.td, b.vpd), (-4., 100., -4., 0.));
        assert_eq!(b.flags, 15);
        let c = resolve([m, 50., 10.], 0., 0., true);
        assert!((humidity(c.t, 10.) - 50.).abs() < 1e-9);
    }
}
