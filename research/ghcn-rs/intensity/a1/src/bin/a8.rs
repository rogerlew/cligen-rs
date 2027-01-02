//! A8 research driver. No changes to the faithful generator or RNG streams.
#[path = "a8/evaluate.rs"]
mod evaluate;
#[path = "a8/shape.rs"]
mod shape;
use cligen::{
    cbk1::Cbk1State,
    cbk4::Cbk4State,
    cbk7::Cbk7State,
    cbk9::Cbk9State,
    modes::{DailyRow, DayGenExit, day_gen, generation_setup},
};
use rayon::prelude::*;
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{BufWriter, Write},
};
const BURNS: [u32; 3] = [0, 131071, 262147];
fn group(file: &str) -> BTreeMap<String, Vec<Vec<f64>>> {
    let mut map = BTreeMap::<String, Vec<Vec<f64>>>::new();
    for row in fs::read_to_string(file).unwrap().lines() {
        let (name, rest) = row.split_once(',').unwrap();
        let values = rest
            .split(',')
            .map(|s| {
                let x = s.parse::<f64>().unwrap();
                assert!(x.is_finite());
                x
            })
            .collect();
        map.entry(name.to_string()).or_default().push(values);
    }
    map
}
fn writer(path: &str) -> BufWriter<File> {
    BufWriter::new(File::create(path).unwrap())
}
fn timing(id: &str, rows: &[Vec<f64>]) -> [f32; 13] {
    let b = fs::read(format!("bins/{id}")).unwrap();
    assert_eq!(rows.len() * 576, b.len());
    let mut freq = [1u32; 12];
    for (r, day) in rows.iter().zip(b.chunks_exact(576)) {
        if r[0] == 0. {
            continue;
        }
        let h: [u32; 24] = std::array::from_fn(|i| {
            day[24 * i..24 * i + 24]
                .chunks_exact(2)
                .map(|v| u16::from_le_bytes([v[0], v[1]]) as u32)
                .sum()
        });
        let a = h.iter().position(|&x| x > 0).unwrap();
        let z = h.iter().rposition(|&x| x > 0).unwrap();
        let p = h.iter().position(|x| x == h.iter().max().unwrap()).unwrap();
        freq[(2 * (p - a) + 1) * 6 / (z + 1 - a)] += 1;
    }
    std::array::from_fn(|i| freq[..i].iter().sum::<u32>() as f32 / freq.iter().sum::<u32>() as f32)
}
fn weather(
    months: &[Vec<f64>],
    wind: &[Vec<f64>],
    tp: &[f32; 13],
    burn: u32,
    years: i32,
) -> (Vec<DailyRow>, Vec<(i32, u32, u32)>) {
    assert_eq!((months.len(), wind.len()), (12, 192));
    let mut b7 = Cbk7State::default();
    let mut b1 = Cbk1State::default();
    let mut b9 = Cbk9State::default();
    b7.burn(burn);
    for (j, r) in months.iter().enumerate() {
        let v: Vec<f32> = r.iter().map(|&x| x as f32).collect();
        assert_eq!(v[0] as usize, j + 1);
        b7.rst[j].copy_from_slice(&v[2..5]);
        b7.prw[j].copy_from_slice(&v[5..7]);
        b7.obmx[j] = v[7];
        b7.obmn[j] = v[8];
        b7.stdtx[j] = v[9];
        b7.stdtm[j] = v[10];
        b7.obsl[j] = v[11];
        b7.stdsl[j] = v[12];
        b1.rh[j] = v[13];
        b9.wi[j] = v[14];
        b7.cvtx[j] = v[9] / (v[7] + 459.67);
        b7.cvtm[j] = v[10] / (v[8] + 459.67);
        b7.cvs[j] = v[12] / v[11];
        let mut c = 0.;
        for k in 0..16 {
            let w = &wind[16 * j + k];
            assert_eq!((w[0] as usize, w[1] as usize), (j + 1, k));
            for i in 0..4 {
                b1.wvl[k][i][j] = w[2 + i] as f32;
            }
            c += b1.wvl[k][0][j];
            b1.dir[j][k] = c * 0.01;
        }
        b1.dir[j][16] = 1.;
        b1.calm[j] = 100. - c;
    }
    let mut st = generation_setup(
        b1,
        Cbk4State {
            iopt: 5,
            ..Default::default()
        },
        b7,
        b9,
        Default::default(),
        months[0][1] as f32,
    );
    assert!(st.bk9.wi.iter().all(|&x| x > st.bk9.ab && x.is_finite()));
    let mut out = Vec::new();
    for y in 2001..2001 + years {
        st.ccl1.zero_year();
        let n = 365 + i32::from(y % 4 == 0 && y != 2100);
        let before = out.len();
        assert_eq!(
            day_gen(
                1,
                y,
                tp,
                &Default::default(),
                2,
                0,
                n,
                None,
                &mut st,
                &mut out
            )
            .unwrap(),
            DayGenExit::YearComplete
        );
        assert_eq!(out.len() - before, n as usize);
    }
    let qc = st
        .process
        .into_metrics(None)
        .cap_give_ups
        .into_iter()
        .map(|v| (v.year, v.month, v.parameter))
        .collect();
    (out, qc)
}
// Counter-keyed SplitMix64, indexed independently of the legacy stream.
fn rank(site: u64, rep: usize, i: usize) -> f64 {
    let mut z = ((site << 32) | (rep as u64) << 24 | i as u64).wrapping_add(0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    (((z ^ (z >> 31)) >> 12) as f64 + 0.5) / 4503599627370496.
}
fn generate() {
    let months = group("weather.csv");
    let wind = group("wind.csv");
    let training = group("training.csv");
    let pairs = group("paired.csv");
    let mut tp = writer("timing.csv");
    let mut times = BTreeMap::new();
    for id in training.keys() {
        let t = timing(id, &training[id]);
        writeln!(tp, "{id},{}", t.map(|v| v.to_string()).join(",")).unwrap();
        times.insert(id, t);
    }
    let sites: Vec<_> = fs::read_to_string("sites.csv")
        .unwrap()
        .lines()
        .skip(1)
        .map(|r| r[..7].to_owned())
        .collect();
    assert_eq!(months.len(), 142);
    let summaries: Vec<_> = sites
        .par_iter()
        .map(|id| {
            let mut q: [Vec<u8>; 12] = Default::default();
            if let Some(rows) = pairs.get(id) {
                for r in rows {
                    q[r[1] as usize - 1].extend_from_slice(&(r[3] as i32).to_le_bytes())
                }
            }
            let mut log = String::new();
            for (j, v) in q.iter().enumerate() {
                fs::write(format!("run/{id}-{j}.obs"), v).unwrap();
            }
            if let Some(rows) = months.get(id) {
                let mut qc = writer(&format!("run/{id}.qc"));
                let mut w = writer(&format!("run/{id}.wet"));
                for (rep, burn) in BURNS.into_iter().enumerate() {
                    let (a, qa) = weather(rows, &wind[id], &times[id], burn, 30);
                    let (b, qb) = weather(rows, &wind[id], &times[id], burn, 100);
                    assert_eq!((a.len(), b.len()), (10957, 36524));
                    assert_eq!(
                        qa,
                        qb.iter()
                            .copied()
                            .filter(|v| v.0 <= 2030)
                            .collect::<Vec<_>>()
                    );
                    assert!(a == b[..a.len()], "prefix {id}");
                    for &(yr, m, p) in &qb {
                        writeln!(qc, "{id},{rep},{yr},{m},{p}").unwrap();
                    }
                    for (i, r) in b.iter().enumerate() {
                        assert!(r.xr >= 0. && r.xr.is_finite() && r.tmng.is_finite());
                        if r.xr == 0. || r.tmng <= 3. {
                            continue;
                        }
                        assert!(
                            (0.0..=1.).contains(&r.tpr)
                                && r.dur > 0.
                                && r.dur <= 24.
                                && r.xmav >= 1.
                                && r.xmav.is_finite(),
                            "{id} {r:?}"
                        );
                        let m = r.mo as usize - 1;
                        let u = rank(id[2..].parse().unwrap(), rep, i);
                        let d = (f64::from(r.xr) * 100.).round().max(1.) as i32;
                        q[m].extend_from_slice(&d.to_le_bytes());
                        q[m].extend_from_slice(&u.to_le_bytes());
                        writeln!(
                            w,
                            "{rep},{},{},{},{},{},{},{}",
                            r.iyear, r.mo, r.jd, r.xr, r.dur, r.tpr, r.xmav
                        )
                        .unwrap();
                    }
                    for (n, x) in [(30, &a), (100, &b)] {
                        let wet = x.iter().filter(|r| r.xr > 0.).count();
                        let warm = x.iter().filter(|r| r.xr > 0. && r.tmng > 3.).count();
                        log += &format!("{id},{rep},{burn},{n},{},{wet},{warm}\n", x.len());
                    }
                }
                w.flush().unwrap();
                qc.flush().unwrap();
            }
            for (j, v) in q.iter().enumerate() {
                let n = fs::metadata(format!("run/{id}-{j}.obs")).unwrap().len() as usize;
                fs::write(format!("run/{id}-{j}.gen"), &v[n..]).unwrap();
            }
            log
        })
        .collect();
    fs::write(
        "runs.csv",
        format!(
            "station,rep,burn,years,days,wet,warm\n{}",
            summaries.join("")
        ),
    )
    .unwrap();
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("generate") => generate(),
        Some("evaluate") => evaluate::execute(),
        _ => panic!("unknown stage"),
    }
}
