//! Depth is integral throughout the experiment. One tick is 1/360,000 mm.
use anyhow::{Result, ensure};
pub const MM: i32 = 360_000;
pub const TOTAL: i32 = 20 * MM;
pub const HOURS: usize = 48;
pub const START: usize = 23 * 60;
pub const MINUTES: usize = HOURS * 60;
pub const SWEEP: usize = 6600;

#[derive(Clone, Copy)]
enum Shape {
    Uniform,
    Triangle(f64),
    Decay,
    Pair(usize),
}
#[derive(Clone, Copy)]
pub struct Template {
    pub name: &'static str,
    pub width: usize,
    pub gap: usize,
    pub phase: usize,
    shape: Shape,
}
impl Template {
    fn new(name: &'static str, shape: Shape, width: usize, phase: usize) -> Self {
        let gap = match shape {
            Shape::Pair(n) => n,
            _ => 0,
        };
        Self {
            name,
            shape,
            width,
            gap,
            phase,
        }
    }
    pub fn series(&self) -> Vec<i32> {
        let mut x = vec![0; MINUTES];
        let n = self.width;
        let start = START + self.phase;
        if let Shape::Pair(gap) = self.shape {
            for t in [start, start + n + gap] {
                x[t..t + n].fill(TOTAL / (2 * n as i32));
            }
        } else {
            let mut prev = 0;
            for i in 1..=n {
                let t = i as f64 / n as f64;
                // Integrated unit-mass pulse. Quantize cumulative depth only once.
                let fraction = match self.shape {
                    Shape::Uniform => t,
                    Shape::Triangle(a) if t <= a => t * t / a,
                    Shape::Triangle(a) => 1. - (1. - t).powi(2) / (1. - a),
                    Shape::Decay => (-4. * t).exp_m1() / (-4_f64).exp_m1(),
                    Shape::Pair(_) => unreachable!(),
                };
                let cum = (fraction * f64::from(TOTAL)).round() as i32;
                x[start + i - 1] = cum - prev;
                prev = cum;
            }
        }
        x
    }
}
pub fn cases() -> Vec<Template> {
    use Shape::*;
    let mut out = vec![];
    for n in [5, 10, 15, 20, 30, 45, 60, 90, 120, 180] {
        let profiles = [
            ("uniform", Uniform),
            ("triangle", Triangle(0.5)),
            ("early", Triangle(0.2)),
            ("late", Triangle(0.8)),
            ("exponential", Decay),
        ];
        for (name, shape) in profiles
            .into_iter()
            .chain([5, 15, 30, 60, 120, 300].map(|g| ("pair", Pair(g))))
        {
            for phase in 0..60 {
                out.push(Template::new(name, shape, n, phase));
            }
        }
    }
    assert_eq!(out.len(), SWEEP);
    // Translate the two-hour architecture example to straddle leap-day midnight.
    out.extend([
        Template::new("steady_two_hours", Uniform, 120, 0),
        Template::new("separate_bursts", Pair(80), 10, 10),
        Template::new("midnight_burst", Uniform, 20, 50),
        Template::new("steady_six_hours", Uniform, 360, 0),
    ]);
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Peak {
    pub depth: i32,
    pub start: usize,
}
/// Width, stride and returned start are in samples of the supplied series.
pub fn rolling(x: &[i32], width: usize, stride: usize) -> Peak {
    let mut sum = x[..width].iter().sum::<i32>();
    let mut best = Peak {
        depth: sum,
        start: 0,
    };
    for i in width..x.len() {
        sum += x[i] - x[i - width];
        let start = i + 1 - width;
        if start.is_multiple_of(stride) && sum > best.depth {
            best = Peak { depth: sum, start };
        }
    }
    best
}
pub fn hourly(x: &[i32]) -> Vec<i32> {
    x.chunks_exact(60).map(|h| h.iter().sum()).collect()
}
/// Sharp interval for twice the maximum 30-minute depth, in ticks per hour.
pub fn limits(h: &[i32]) -> (i32, i32) {
    let lower = *h.iter().max().unwrap();
    let pair = h.windows(2).map(|p| p[0] + p[1]).max().unwrap_or(lower);
    (lower, 2 * pair)
}
#[derive(Debug, PartialEq, Eq)]
pub enum Support {
    Complete,
    Missing,
    Trace,
    Dry,
    Left,
    Right,
    Multiple,
}
/// Only for a proposed single event with dry margins. End points are exclusive.
pub fn support(x: &[Option<i32>], trace: bool) -> Support {
    if x.iter().any(Option::is_none) {
        return Support::Missing;
    }
    if trace {
        return Support::Trace;
    }
    let mut wet = x
        .iter()
        .enumerate()
        .filter_map(|(i, &v)| (v? > 0).then_some(i));
    let Some(mut prev) = wet.next() else {
        return Support::Dry;
    };
    if prev < 360 {
        return Support::Left;
    }
    for i in wet {
        if i - prev > 360 {
            return Support::Multiple;
        }
        prev = i;
    }
    if x.len() - prev - 1 < 360 {
        return Support::Right;
    }
    Support::Complete
}
pub fn cumulative(x: &[i32]) -> Vec<i32> {
    let mut out = Vec::with_capacity(578);
    for day in x.chunks_exact(1440) {
        let mut depth = 0;
        out.push(depth);
        for block in day.chunks_exact(5) {
            depth += block.iter().sum::<i32>();
            out.push(depth);
        }
    }
    out
}
pub fn check_export(x: &[i32], h: &[i32], cum: &[i32]) -> Result<()> {
    ensure!(x.len() == MINUTES && h.len() == HOURS && cum.len() == 578);
    ensure!(
        x.iter().all(|&d| (0..=TOTAL).contains(&d))
            && x.iter().map(|&v| i64::from(v)).sum::<i64>() == i64::from(TOTAL)
    );
    ensure!(h == hourly(x), "fixed hours changed");
    for (d, day) in cum.chunks_exact(289).enumerate() {
        ensure!(
            day[0] == 0 && day.windows(2).all(|w| w[1] >= w[0]),
            "invalid daily reset or reversal"
        );
        for (i, pair) in day.windows(2).enumerate() {
            let start = d * 1440 + i * 5;
            ensure!(
                pair[1] - pair[0] == x[start..start + 5].iter().sum::<i32>(),
                "increment mismatch"
            );
        }
        for i in 0..24 {
            ensure!(
                day[(i + 1) * 12] - day[i * 12] == h[d * 24 + i],
                "hour mismatch"
            );
        }
    }
    Ok(())
}

/// Construct both extrema on a five-minute grid. Work in twelfths of a
/// tick so a uniform hour can always be represented without rounding.
pub fn verify_limits(h: &[i32]) -> Result<()> {
    let (lower, upper) = limits(h);
    let split = h
        .windows(2)
        .enumerate()
        .max_by_key(|(_, p)| p[0] + p[1])
        .unwrap()
        .0;
    let uniform: Vec<_> = h.iter().flat_map(|&v| [v; 12]).collect();
    let mut burst = uniform.clone();
    burst[split * 12..split * 12 + 24].fill(0);
    burst[split * 12 + 11] = 12 * h[split];
    burst[split * 12 + 12] = 12 * h[split + 1];
    for (bins, bound) in [(uniform, lower), (burst, upper)] {
        ensure!(
            bins.chunks_exact(12)
                .zip(h)
                .all(|(hour, v)| hour.iter().sum::<i32>() == 12 * v)
        );
        ensure!(2 * rolling(&bins, 6, 1).depth == 12 * bound);
    }
    Ok(())
}
/// Window starts can cross daily resets. Difference first, then concatenate.
pub fn from_export(cumulative: &[i32], width_min: usize) -> Peak {
    let depths: Vec<_> = cumulative
        .chunks_exact(289)
        .flat_map(|day| day.windows(2).map(|p| p[1] - p[0]))
        .collect();
    let p = rolling(&depths, width_min / 5, 1);
    Peak {
        depth: p.depth,
        start: p.start * 5,
    }
}
