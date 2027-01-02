use super::{group, shape::Shape, writer};
use arrow_array::{Array, Int32Array, LargeListArray};
use chrono::NaiveDate;
use cligen::{
    cbk3::Cbk3State,
    cbk4::Cbk4State,
    cbk5::Cbk5State,
    cbk7::Cbk7State,
    cbk9::Cbk9State,
    crandom3::Crandom3State,
    deviates::DstgState,
    quality::process::ProcessCounters,
    rng::randn,
    storm::{storm_block, wet_day_duration},
};
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use rayon::prelude::*;
use std::{
    fs::{self, File},
    io::Write,
};
#[derive(Default)]
struct Stream {
    b7: Cbk7State,
    b9: Cbk9State,
    cr: Crandom3State,
    dg: DstgState,
    ctr: ProcessCounters,
}
impl Stream {
    fn start() -> Self {
        let mut s = Self::default();
        s.b9.rn1 = randn(&mut s.b7.k7);
        s.b7.tmxg = 20.;
        s.b7.tmng = 10.;
        s
    }
    fn draw(&mut self, m: i32, p: f64, wi: f64, tp: &[f32; 13]) -> Shape {
        let b3 = Cbk3State {
            ida: 1,
            ..Default::default()
        };
        let b4 = Cbk4State {
            iopt: 6,
            mo: m,
            ..Default::default()
        };
        let mut b5 = Cbk5State::default();
        b5.r[0] = (p / 25.4) as f32;
        self.b9.wi[m as usize - 1] = wi as f32;
        self.cr.mox = m;
        let d = wet_day_duration(
            &b3,
            &b4,
            &mut b5,
            &mut self.b7,
            &mut self.b9,
            &mut self.dg,
            &mut self.cr,
            &mut self.ctr,
        );
        let s = storm_block(
            d,
            tp,
            2,
            &Default::default(),
            &b3,
            &b4,
            &mut b5,
            &mut self.b7,
            &mut self.b9,
            &mut self.dg,
            &mut self.cr,
            &mut self.ctr,
        );
        Shape::legacy(s.dur.into(), s.tpr.into(), s.xmav.into())
    }
}
struct Draws {
    data: Vec<u8>,
    i: usize,
}
impl Draws {
    fn take<const N: usize>(&mut self, p: f64) -> [f64; N] {
        let mut get = |n| {
            let i = self.i;
            self.i += n;
            &self.data[i..i + n]
        };
        let d = i32::from_le_bytes(get(4).try_into().unwrap());
        assert_eq!(d, (p * 100.).round().max(1.) as i32);
        std::array::from_fn(|_| f64::from_le_bytes(get(8).try_into().unwrap()))
    }
}
fn load(id: &str, kind: &str) -> [Draws; 12] {
    std::array::from_fn(|j| Draws {
        data: fs::read(format!("draw/{id}-{j}.{kind}")).unwrap(),
        i: 0,
    })
}
fn rain(id: &str) -> Int32Array {
    let file = File::open(format!("native/{id}.parquet")).unwrap();
    let b = ParquetRecordBatchReaderBuilder::try_new(file)
        .unwrap()
        .build()
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    let a = b
        .column_by_name("native")
        .unwrap()
        .as_any()
        .downcast_ref::<LargeListArray>()
        .unwrap()
        .value(0);
    assert_eq!(a.null_count(), 0);
    a.as_any().downcast_ref::<Int32Array>().unwrap().clone()
}
const N: usize = 64;
fn matched(id: &str, dates: &[Vec<f64>], tp: [f32; 13]) {
    let mut out = writer(&format!("scores/{id}.paired"));
    let mut streams = [Stream::start(), Stream::start()];
    let mut draws = load(id, "obs");
    let b = rain(id);
    let start = NaiveDate::from_ymd_opt(2019, 1, 1).unwrap();
    for row in dates {
        let (y, m, day, p) = (row[0] as i32, row[1] as i32, row[2] as u32, row[3] / 100.);
        let dt = NaiveDate::from_ymd_opt(y, m as u32, day).unwrap();
        let i = ((dt - start).num_days() * 24 - row[6] as i64) as usize * 12;
        let bins = &b.values()[i..i + 288];
        assert!(bins.iter().all(|&x| x >= 0) && bins.iter().sum::<i32>() == row[3] as i32);
        let wet: Vec<_> = (0..288).filter(|&i| bins[i] > 0).collect();
        let gap = wet.windows(2).any(|w| w[1] - w[0] >= 13);
        let span = wet[wet.len() - 1] + 1 - wet[0];
        let peak = bins
            .iter()
            .position(|x| x == bins.iter().max().unwrap())
            .unwrap();
        let rel = (peak as f64 + 0.5 - wet[0] as f64) / span as f64;
        let a = draws[m as usize - 1].take::<N>(p);
        let mut all = [[Shape::legacy(1., 0.5, 2.); N]; 3];
        for j in 0..2 {
            if std::env::var_os("A8_TRACE").is_some() {
                println!("{id},{dt},{j}");
            }
            for v in &mut all[j] {
                *v = streams[j].draw(m, p, row[4 + j], &tp);
            }
        }
        for j in 0..N {
            assert_eq!(all[0][j].t, all[1][j].t);
            all[2][j] = Shape::direct(p, all[0][j].t, a[j]);
        }
        for (name, shapes) in ["MX", "Adjusted", "Bounds"].into_iter().zip(all) {
            let v = shapes.map(|s| s.measure(p));
            let mut rates = v.map(|r| r.i);
            let mut energy = v.map(|r| r.e);
            let mut durations = shapes.map(|s| s.d);
            let mut ei = v.map(|r| r.i * r.e);
            for x in [&mut rates, &mut energy, &mut durations, &mut ei] {
                x.sort_unstable_by(f64::total_cmp);
            }
            let avg = |x: [f64; N]| x.iter().sum::<f64>() / N as f64;
            let med = |x: &[f64; N]| (x[31] + x[32]) / 2.;
            let vals = [
                med(&rates),
                rates[57],
                rates[63],
                avg(rates),
                med(&energy),
                avg(energy),
                med(&ei),
                avg(ei),
                med(&durations),
                avg(durations),
                avg(shapes.map(|s| s.t)),
                avg(v.map(|r| r.cont)),
                avg(shapes.map(|s| f64::from(s.d <= 0.5))),
                avg(shapes.map(|s| f64::from(s.limit))),
                avg(v.map(|r| r.peak)),
                v.iter().map(|s| s.residual).fold(0., f64::max),
            ];
            writeln!(
                out,
                "{id},{y},{m},{day},{name},{},{},{},{rel},{}",
                span as f64 / 12.,
                wet.len() as f64 / 12.,
                u8::from(gap),
                vals.map(|x| x.to_string()).join(",")
            )
            .unwrap();
        }
    }
    assert!(draws.iter().all(|q| q.i == q.data.len()));
    out.flush().unwrap();
}
fn generated(id: &str) {
    let mut draws = load(id, "gen");
    let mut out = writer(&format!("scores/{id}.generated"));
    for row in fs::read_to_string(format!("run/{id}.wet")).unwrap().lines() {
        let mut fields = row.split(',');
        let [rep, y, m, dom] =
            std::array::from_fn(|_| fields.next().unwrap().parse::<usize>().unwrap());
        let [p, d, t, r] =
            std::array::from_fn(|_| f64::from(fields.next().unwrap().parse::<f32>().unwrap()));
        let [a] = draws[m - 1].take(p);
        let legacy = Shape::legacy(d, t, r);
        let direct = Shape::direct(p, t, a);
        let x = legacy.measure(p);
        let v = direct.measure(p);
        writeln!(out,"{id},{rep},{y},{m},{dom},{p},{t},{a},{d},{r},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",x.cont,x.i,x.e,x.peak,direct.d,direct.r,v.cont,v.i,v.e,v.peak,u8::from(direct.long),u8::from(direct.limit),u8::from(direct.floor),v.residual.max(x.residual)).unwrap();
    }
    assert!(draws.iter().all(|q| q.i == q.data.len()));
    out.flush().unwrap();
}
pub(super) fn execute() {
    fs::create_dir_all("scores").unwrap();
    let pairs = group("paired.csv");
    let t = group("timing.csv");
    pairs
        .par_iter()
        .for_each(|(id, r)| matched(id, r, std::array::from_fn(|i| t[id][0][i] as f32)));
    if std::env::var_os("A8_TRACE").is_some() {
        return;
    }
    group("weather.csv")
        .par_iter()
        .for_each(|(id, _)| generated(id));
}
