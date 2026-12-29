use super::*;
use inputs::*;
#[path = "physics.rs"]
mod physics;
use physics::*;
#[path = "policy.rs"]
mod policy;
struct Obs {
    t: Vec<f64>,
    rh: Vec<f64>,
    td: Vec<f64>,
}
fn at(x: &[f64], i: usize) -> f64 {
    x[i]
}
impl Obs {
    fn visible(&self, i: usize) -> f64 {
        anchor(self.t[i], self.rh[i], self.td[i])
    }
}
include!("moist_kernel.rs");

fn departures(s: &Target, axis: &Axis) -> Result<Vec<[f64; 3]>> {
    let mut sum = vec![[0.; 3]; s.len()];
    let mut weight = sum.clone();
    for e in links(s, "dew_point_temperature")? {
        let optional = |key: &str| -> Result<Vec<f64>> {
            let df = frame(format!("screen/{}/panels.parquet", e.id))?;
            if df.column("element")?.str()?.iter().any(|f| f == Some(key)) {
                panel(s, &e, key)
            } else {
                Ok(vec![f64::NAN; s.len()])
            }
        };
        let mut o = Obs {
            t: optional("temperature")?,
            rh: optional("relative_humidity")?,
            td: panel(s, &e, "dew_point_temperature")?,
        };
        let t = weather(s, &e.cell, "temperature_2m")?;
        screen(&mut o, &t);
        let donor = fit(&o, t, weather(s, &e.cell, "dew_point_2m")?, vec![], axis);
        let w = (-e.dz.abs() / 0.75).exp() / e.distance.powi(2);
        for (i, b) in donor.bias.iter().enumerate() {
            for (j, &v) in b.iter().enumerate() {
                if v.is_finite() {
                    sum[i][j] += v * w;
                    weight[i][j] += w;
                }
            }
        }
    }
    Ok(sum
        .into_iter()
        .zip(weight)
        .map(|(a, b)| std::array::from_fn(|j| if b[j] > 0. { a[j] / b[j] } else { f64::NAN }))
        .collect())
}
// Pilot-specific consistency review. Keep raw measurements in the database.
fn screen(o: &mut Obs, grid: &[f64]) {
    for (i, &g) in grid.iter().enumerate() {
        if (o.t[i] - g).abs() > 25. {
            o.t[i] = f64::NAN;
            o.rh[i] = f64::NAN;
            o.td[i] = f64::NAN;
        }
        if o.td[i] > 40. || o.td[i] > o.t[i] {
            o.td[i] = f64::NAN;
        }
        if o.t[i].is_nan()
            && o.td[i].is_finite()
            && o.rh[i] > 0.
            && (inverse(100. * sat(o.td[i]) / o.rh[i]) - g).abs() > 25.
        {
            o.rh[i] = f64::NAN;
        }
    }
}
pub(super) fn run(s: &Target) -> Result<()> {
    let id = &s.id;
    let df = frame(format!("obs/{id}.parquet"))?;
    let mut o = Obs {
        t: col(&df, "temperature")?,
        rh: col(&df, "relative_humidity")?,
        td: col(&df, "dew_point_temperature")?,
    };
    let axis = Axis::new(s.lo, s.hi);
    let prism = prism(s)?;
    let cell = grid::cell(s.lat, s.lon);
    let t = weather(s, &cell, "temperature_2m")?;
    screen(&mut o, &t);
    let air = air::predict(s, &axis, &o.t, &t, prism.as_ref())?;
    let loc = fit(
        &o,
        t,
        weather(s, &cell, "dew_point_2m")?,
        weather(s, &cell, "precipitation")?,
        &axis,
    );
    let delta = departures(s, &axis)?;
    let spatial = |j: usize| -> Vec<f64> {
        (0..s.len())
            .map(|i| {
                loc.corrected[i][j]
                    + if delta[i][j].is_finite() {
                        delta[i][j]
                    } else {
                        0.
                    }
            })
            .collect()
    };
    let (mut d, mut q) = (spatial(0), spatial(2));
    let gap: Vec<_> = o.t.iter().zip(&loc.dew).map(|(t, v)| t - v).collect();
    bridge(&loc.dew, &mut d, false);
    bridge(&gap, &mut q, false);
    let mut fixed: Vec<_> = (0..s.len())
        .map(|i| joint(air[i], d[i], q[i], true).1)
        .collect();
    let pmm = if let Some(grid) = &prism {
        daily(&axis, &loc.dew, &mut fixed, &grid.dew);
        None
    } else {
        Some(chained(&loc, &air, &axis, id, &delta)?)
    };
    let gaps = policy::gaps(&loc.dew);
    let (mut temp, mut rh, mut dew, mut flags) = (vec![], vec![], vec![], vec![]);
    for i in 0..s.len() {
        let raw = [o.t[i], o.rh[i], o.td[i]];
        let mut models = [(air[i], fixed[i]); 10];
        if let Some(v) = &pmm {
            models[6].1 = v[i];
        }
        let (_, (_, td)) = policy::predictions(s.prism, s.prism, gaps[i], raw, &models)[5];
        let y = resolve(raw, air[i], td, true);
        ensure!(
            y.t.is_finite()
                && y.td.is_finite()
                && (0.0..=100.).contains(&y.rh)
                && y.e.is_finite()
                && y.vpd.is_finite(),
            "{id} thermodynamics {i}"
        );
        temp.push(y.t);
        dew.push(y.td);
        rh.push(y.rh);
        flags.push(y.flags);
    }
    write(
        &PathBuf::from(format!("thermal/{id}.parquet")),
        df!("station"=>vec![id.as_str();s.len()],"hr"=>(s.lo as i32..s.hi as i32).collect::<Vec<_>>(),
 "temp_c"=>temp,"dew_c"=>dew,"rh_pct"=>rh,"thermo_flags"=>flags)?,
    )
}
