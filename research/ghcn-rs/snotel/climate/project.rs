//! Project unmasked AWDB data using the same acceptance rules as the independent screen.
use super::*;
fn save(dir: &str, sid: i32, mut df: DataFrame) -> Result<()> {
    ParquetWriter::new(File::create(format!("{dir}/{sid}.parquet"))?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}
fn station(line: &str, sites: &BTreeMap<String, Site>) -> Result<()> {
    let f = line.split_whitespace().collect::<Vec<_>>();
    ensure!(f.len() == 8);
    let sid = f[0].parse::<i32>()?;
    let site = &sites[f[1]];
    let lo = f[2].parse::<usize>()?;
    let stop = f[3].parse::<usize>()?;
    ensure!(lo >= site.hours.start && stop <= site.hours.end && stop <= H && lo < stop);
    let mut x: Vec<_> = CHANNELS.iter().map(|_| Signal::default()).collect();
    load(site, &mut x)?;
    for (k, v) in x.iter_mut().enumerate() {
        v.apply_range(k);
    }
    let value = |k: usize, i| {
        let v = x[k].get(i);
        v.is_finite().then_some(v)
    };
    let grade = |k: usize, i: usize| {
        if value(k, i).is_some() {
            i32::from(x[k].grades[i])
        } else {
            0
        }
    };
    let hr = lo..stop;
    let days = lo.div_ceil(24)..stop / 24;
    let times = |r: Range<usize>| r.map(|t| t as i32).collect::<Vec<_>>();
    let c = |v: f64| (v - 32.) * 5. / 9.;
    let mm = |v: f64| v * 25.4;
    let col = |k: usize, shift: usize, convert: fn(f64) -> f64| {
        hr.clone()
            .map(|t| value(k, t + shift).map(convert))
            .collect::<Vec<_>>()
    };
    let q = |k: usize, shift: usize| hr.clone().map(|t| grade(k, t + shift)).collect::<Vec<_>>();
    let day = |k: usize, convert: fn(f64) -> f64| {
        days.clone()
            .map(|d| value(k, d).map(convert))
            .collect::<Vec<_>>()
    };
    let dq = |k: usize| days.clone().map(|d| grade(k, d)).collect::<Vec<_>>();
    save(
        "observed",
        sid,
        df!("t"=>times(hr.clone()),"temp"=>col(0,0,c),"qc"=>q(0,0))?,
    )?;
    save(
        "controls",
        sid,
        df!("day"=>times(days.clone()),"low"=>day(16,c),"high"=>day(17,c),"ql"=>dq(16),"qh"=>dq(17),"total"=>day(15,mm),"qp"=>dq(15))?,
    )?;
    save(
        "precip",
        sid,
        df!("t"=>times(hr.clone()),"gauge"=>col(1,0,mm),"qg"=>q(1,0),"direct"=>col(2,1,mm),"qp"=>q(2,1))?,
    )?;
    // Keep sparse channels separate from the dense axes.
    let aux = hr
        .filter(|&t| (3..=9).any(|k| value(k, t + usize::from((4..=6).contains(&k))).is_some()))
        .collect::<Vec<_>>();
    let sensor = |k: usize| {
        aux.iter()
            .map(|&t| value(k, t + usize::from((4..=6).contains(&k))))
            .collect::<Vec<_>>()
    };
    let flag = |k: usize| {
        aux.iter()
            .map(|&t| grade(k, t + usize::from((4..=6).contains(&k))))
            .collect::<Vec<_>>()
    };
    save(
        "aux",
        sid,
        df!("sid"=>vec![sid;aux.len()],"t"=>aux.iter().map(|&t|t as i32).collect::<Vec<_>>(),
        "instant"=>sensor(3),"qi"=>flag(3),"mean_rh"=>sensor(4),"qm"=>flag(4),"mph"=>sensor(5),"qs"=>flag(5),
        "bearing"=>sensor(6),"qd"=>flag(6),"dew_f"=>sensor(7),"qt"=>flag(7),
        "sradv"=>sensor(8),"qa"=>flag(8),"swinv"=>sensor(9),"qb"=>flag(9))?,
    )
}
pub fn run() -> Result<()> {
    let sites = roster()?;
    for d in ["observed", "controls", "precip", "aux"] {
        fs::create_dir(d)?;
    }
    let text = fs::read_to_string("windows")?;
    ensure!(text.lines().count() == 652);
    text.par_lines().try_for_each(|line| station(line, &sites))
}
