//! Rainfall-only analogs. No file, scorer or consumer dependencies.
use std::ops::Range;

pub const N: usize = 256;
pub const K: usize = 64;
pub const SEED: u64 = 20261229;
// A bin value is the constant number of 1/360000 mm ticks in each
// of its five minutes. Sum of twelve bin values per 0.01 mm.
pub const SCALE: i32 = 720;
pub const TAIL: i32 = 1400 * SCALE;

#[derive(Debug)]
pub struct Storm {
    pub site: usize,
    pub key: u64,
    pub span: Range<i32>,
    pub h: Vec<i32>,
    pub wet: Vec<usize>,
    peak: usize,
    features: [f32; 14],
}
impl Storm {
    pub fn new(site: usize, wban: u64, start: i32, h: Vec<i32>) -> Self {
        let wet: Vec<_> = (0..h.len()).filter(|&i| h[i] > 0).collect();
        let max = *h.iter().max().unwrap();
        let peak = wet.iter().position(|&i| h[i] == max).unwrap();
        let i = wet[peak];
        let total = h.iter().sum::<i32>();
        let longest = h.split(|&x| x == 0).map(<[i32]>::len).max().unwrap();
        let share = |n| {
            if h.len() <= n {
                1.0
            } else {
                h.windows(n).map(|x| x.iter().sum::<i32>()).max().unwrap() as f32 / total as f32
            }
        };
        let mut features = [0.; 14];
        features[..8].copy_from_slice(&[
            (max as f32 / 100.).ln(),
            (total as f32 / 100.).ln(),
            (wet.len() as f32).ln(),
            ((h.len() - 12) as f32).ln(),
            share(3),
            share(6),
            share(24),
            longest as f32 / wet.len() as f32,
        ]);
        for (k, j) in [i - 3, i - 2, i - 1, i + 1, i + 2, i + 3]
            .into_iter()
            .enumerate()
        {
            features[k + 8] = h[j] as f32 / max as f32;
        }
        Self {
            site,
            key: (wban << 32) | start as u64,
            span: start..start + h.len() as i32,
            h,
            wet,
            peak,
            features,
        }
    }
    pub fn max(&self) -> i32 {
        self.h[self.wet[self.peak]]
    }
    pub fn compatible(&self, other: &Self) -> bool {
        self.span.end + 168 <= other.span.start || other.span.end + 168 <= self.span.start
    }
    pub fn donor_hour(&self, j: usize, d: &Self) -> usize {
        let rank = if j < self.peak {
            (j * d.peak + self.peak / 2) / self.peak
        } else if j > self.peak {
            let n = self.wet.len() - 1 - self.peak;
            d.peak + ((j - self.peak) * (d.wet.len() - 1 - d.peak) + n / 2) / n
        } else {
            d.peak
        };
        d.wet[rank]
    }
}
// SplitMix64 finalizer. Low eight bits of the counter encode member.
pub fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
pub fn counter(key: u64, j: usize) -> u64 {
    mix((1 << 62) ^ ((key << 8) | j as u64) ^ SEED)
}
pub fn draw(key: u64, j: usize) -> usize {
    (counter(key, j) >> 58) as usize
}
pub fn nearest(q: &Storm, all: &[Storm], eligible: &[bool]) -> Vec<i32> {
    let mut distances = Vec::with_capacity(all.len());
    for (i, e) in all.iter().enumerate() {
        if eligible[e.site] && q.compatible(e) {
            let mut sum = 0f32;
            for k in 0..14 {
                sum += (e.features[k] - q.features[k]).powi(2);
            }
            distances.push((sum.to_bits(), mix(e.key ^ SEED), i as i32));
        }
    }
    assert!(distances.len() >= K);
    distances.select_nth_unstable(K - 1);
    distances[..K].sort_unstable();
    distances[..K].iter().map(|x| x.2).collect()
}

pub fn width(h: &Storm, obs: &[i32]) -> usize {
    let n = h.wet.len();
    (obs.iter().filter(|&&v| v > 0).count() + n / 2) / n
}
fn allocate(out: &mut [i32], total: i32, weights: &[i32], sum: i32) {
    let mut cum = 0i64;
    let mut prior = 0;
    for (v, &w) in out.iter_mut().zip(weights) {
        cum += i64::from(w) * i64::from(total);
        let next = ((cum + i64::from(sum / 2)) / i64::from(sum)) as i32;
        *v = next - prior;
        prior = next;
    }
    assert_eq!(prior, total);
}
pub fn reconstruct(
    q: &Storm,
    d: &Storm,
    obs: &[i32],
    width: usize,
    single: &mut [i32],
    multi: &mut [i32],
) {
    allocate_event(q, d, obs, Some((width, single)), multi)
}
pub fn multi_only(q: &Storm, d: &Storm, obs: &[i32], multi: &mut [i32]) {
    allocate_event(q, d, obs, None, multi)
}
fn allocate_event(
    q: &Storm,
    d: &Storm,
    obs: &[i32],
    mut pulse: Option<(usize, &mut [i32])>,
    multi: &mut [i32],
) {
    // Scratch buffers are private to one query. Dry bins start and stay zero.
    for (j, &t) in q.wet.iter().enumerate() {
        let k = q.donor_hour(j, d);
        let weights = &obs[k * 12..k * 12 + 12];
        let sum = d.h[k];
        let total = q.h[t] * SCALE;
        allocate(&mut multi[12 * t..12 * t + 12], total, weights, sum);
        let Some((width, single)) = pulse.as_mut() else {
            continue;
        };
        let width = *width;
        // Nearest integral start to centroid - width/2. Half-bin ties go later.
        let moment = weights
            .iter()
            .enumerate()
            .map(|(i, v)| (2 * i as i32 + 1) * v)
            .sum::<i32>();
        let left =
            ((moment + (1 - width as i32) * sum) / (2 * sum)).clamp(0, 12 - width as i32) as usize;
        let row = &mut single[t * 12..t * 12 + 12];
        row.fill(0);
        allocate(&mut row[left..left + width], total, &[1; 12], width as i32);
    }
}
pub fn uniform(q: &Storm) -> Vec<i32> {
    q.h.iter().flat_map(|v| [v * (SCALE / 12); 12]).collect()
}
pub fn valid(q: &Storm, x: &[i32]) -> bool {
    x.len() == q.h.len() * 12
        && x.chunks_exact(12)
            .zip(&q.h)
            .all(|(row, h)| row.iter().all(|&v| v >= 0) && row.iter().sum::<i32>() == h * SCALE)
}
/// [30 min depth, 60 min depth, earliest maximizing start, wet minutes].
/// The depth units here are 1/72000 mm.
pub fn summary(x: &[i32]) -> [i32; 4] {
    let (mut short, mut long) = (0, 0);
    let mut y = [0; 4];
    for (i, &v) in x.iter().enumerate() {
        short += v;
        long += v;
        if i >= 6 {
            short -= x[i - 6];
        }
        if i >= 12 {
            long -= x[i - 12];
        }
        if short > y[0] {
            y[0] = short;
            y[2] = (i as i32 - 5) * 5;
        }
        y[1] = y[1].max(long);
        y[3] += 5 * i32::from(v > 0);
    }
    y
}
