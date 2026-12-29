use super::*;
use inputs::*;
include!("storm_kernel.rs");

// Frozen pilot spike review only. Keep originals in the observation columns.
fn spike(y: f64) -> bool {
    matches!(y, 152.4 | 203.2 | 228.6)
}
fn gauges(s: &Target) -> Result<Vec<Forecast>> {
    let mut z = vec![Forecast::default(); s.len()];
    let mut weights = vec![0.; s.len()];
    for e in links(s, "precipitation")? {
        let w = 1. / e.distance.powi(2);
        for (i, y) in panel(s, &e, "precipitation")?.into_iter().enumerate() {
            if y.is_finite() && !spike(y) {
                weights[i] += w;
                z[i].mm += w * y;
                z[i].p += w * f64::from(y > 0.);
                z[i].n += 1;
            }
        }
    }
    for (a, w) in z.iter_mut().zip(weights) {
        if w > 0. {
            a.mm /= w;
            a.p /= w;
        }
    }
    Ok(z)
}
pub(super) fn run(s: &Target) -> Result<()> {
    let id = &s.id;
    let mut x = col(&frame(format!("obs/{id}.parquet"))?, "precipitation")?;
    for y in &mut x {
        if spike(*y) {
            *y = f64::NAN;
        }
    }
    let grid = weather(s, &grid::cell(s.lat, s.lon), "precipitation")?;
    let weather: Vec<_> = grid
        .into_iter()
        .zip(gauges(s)?)
        .map(|(era, gauge)| Weather { era, gauge })
        .collect();
    let mut wet = vec![];
    let mut groups: [Vec<f64>; 5] = Default::default();
    let mut bins: [[Vec<f64>; 6]; 5] = Default::default();
    let mut count = 0;
    for (&y, w) in x.iter().zip(&weather) {
        if y.is_finite() {
            count += 1;
        }
        if y > 0. {
            let (a, b) = w.bins();
            wet.push(y);
            groups[a].push(y);
            bins[a][b].push(y);
        }
    }
    ensure!(!wet.is_empty() && wet.len() < count);
    let transitions = transitions(&x, &weather)?;
    let (p, reverse) = smooth(
        &transitions,
        &x,
        x.iter().filter(|&&v| v > 0.).count() as f64 / count as f64,
    );
    // Published member zero is fixed in advance for the continuous path.
    let mut next = false;
    for i in (0..s.len()).rev() {
        if x[i].is_finite() {
            next = x[i] > 0.;
            continue;
        }
        let [u, v] = uniforms(id, 0, s.lo + i);
        next = u < reverse[i][usize::from(next)];
        let (a, b) = weather[i].bins();
        x[i] = if next {
            amount(v, &bins[a][b], &groups[a], &wet)
        } else {
            0.
        };
    }
    write(
        &PathBuf::from(format!("rain/{id}.parquet")),
        df!("station"=>vec![id.as_str();s.len()],"hr"=>(s.lo as i32..s.hi as i32).collect::<Vec<_>>(),
 "precip_mm"=>x,"wet_probability"=>p.into_iter().map(|a|a[1]).collect::<Vec<_>>(),"rain_donors"=>weather.iter().map(|w|w.gauge.n as i32).collect::<Vec<_>>())?,
    )
}
