//! Retrospective precipitation holdouts. All indices are local standard hours.
//! No derived increments or alternate gauges are exported as model inputs.
use super::*;
use std::fmt::Write;
const DIRECT: &str = "2170:NV:SNTL";
const SERIES: [usize; 4] = [0, 1, 15, 2];
const LABELS: [&str; 4] = ["temp", "gauge", "daily", "direct"];

fn rank(id: &str, key: &str) -> u64 {
    let hash = Sha256::digest(format!("sntl-precip-v1/{id}/{key}").as_bytes());
    u64::from_be_bytes(hash[..8].try_into().unwrap())
}
fn station_hold(id: &str) -> bool {
    id != DIRECT && rank(id, "station").is_multiple_of(5)
}
fn fold(held: bool, y: i32) -> &'static str {
    match (held, y) {
        (true, 2019..=2021) => "excluded",
        (true, 2022..) => "both",
        (true, _) => "station",
        (false, 2022..) => "time",
        _ => "development",
    }
}
fn hour(y: i32, m: u32, d: u32) -> usize {
    (NaiveDate::from_ymd_opt(y, m, d).unwrap() - NaiveDate::from_ymd_opt(1980, 1, 1).unwrap())
        .num_days() as usize
        * 24
}
struct Window {
    id: String,
    span: Range<usize>,
    era: Range<usize>,
    strict: bool,
    expected: [usize; 4],
}
impl Window {
    fn parse(line: &str) -> Result<Self> {
        let (id, nums) = line.split_once(' ').context("window")?;
        let n = nums
            .split_whitespace()
            .map(str::parse::<usize>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        ensure!(n.len() == 9 && n[0] < n[1] && n[1] <= H);
        Ok(Self {
            id: id.into(),
            span: n[0]..n[1],
            era: n[2]..n[3],
            strict: n[4] == 1,
            expected: n[5..].try_into().unwrap(),
        })
    }
}
struct Block {
    kind: &'static str,
    fold: &'static str,
    core: Range<usize>,
    mask: Range<usize>,
    gauge: Range<usize>,
    era: bool,
}
struct Plan<'a> {
    w: &'a Window,
    signals: &'a [Signal],
    blocks: Vec<Block>,
    protected: Vec<bool>,
    used: Vec<bool>,
}
fn source(k: usize, t: usize) -> usize {
    match k {
        2 => t / 24,
        3 => t + 1,
        _ => t,
    }
}
fn ticks(k: usize, r: &Range<usize>) -> std::iter::StepBy<Range<usize>> {
    let step = if k == 2 { 24 } else { 1 };
    ((r.start.div_ceil(step) * step)..(r.end / step * step)).step_by(step)
}
fn visible(s: &[Signal], k: usize, t: usize) -> bool {
    s[SERIES[k]].get(source(k, t)).is_finite()
}

impl<'a> Plan<'a> {
    fn new(w: &'a Window, signals: &'a [Signal]) -> Result<Self> {
        let mut protected = vec![false; DAYS];
        for (k, label) in LABELS.iter().enumerate() {
            for r in [&w.span, &w.era] {
                if r.is_empty() {
                    continue;
                }
                let mut labels = ticks(k, r).filter(|&t| visible(signals, k, t));
                if let Some(t) = labels.next() {
                    protected[t / 24] = true
                }
                if let Some(t) = labels.next_back() {
                    protected[t / 24] = true
                }
            }
            let n = ticks(k, &w.span)
                .filter(|&t| visible(signals, k, t))
                .count();
            ensure!(
                n == w.expected[k],
                "{} {} accepted {n}, screen {}",
                w.id,
                label,
                w.expected[k]
            );
        }
        Ok(Self {
            w,
            signals,
            blocks: vec![],
            protected,
            used: vec![false; DAYS],
        })
    }
    fn place(
        &mut self,
        y: i32,
        kind: &'static str,
        start: usize,
        days: usize,
        short: usize,
    ) -> bool {
        let end = start + days * 24;
        let outage = kind == "outage";
        let guard = if outage { 24 } else { 0 };
        let Some(a) = start.checked_sub(guard) else {
            return false;
        };
        let b = end + guard;
        if a < self.w.span.start
            || b >= self.w.span.end
            || a < hour(y, 1, 1)
            || b >= hour(y + 1, 1, 1)
            || self.protected[a / 24..b / 24].contains(&true)
            || self.used[(a / 24).saturating_sub(1)..=(b / 24).min(DAYS - 1)].contains(&true)
            || !(start..end)
                .step_by(24)
                .all(|t| visible(self.signals, 2, t))
        {
            return false;
        }
        let era = a >= self.w.era.start && b < self.w.era.end;
        // Never split the same event across the two cohort boundaries.
        if !era && a < self.w.era.end && b >= self.w.era.start {
            return false;
        }
        if !outage && kind != "october" && start == hour(y, 9, 30) {
            return false;
        }
        let gauge = match kind {
            "outage" => a..b,
            "short" => {
                let offset =
                    1 + rank(&self.w.id, &format!("offset/{start}")) as usize % (24 - short);
                start + offset..start + offset + short
            }
            _ => start + 1..end,
        };
        if !outage {
            let g = |t| visible(self.signals, 1, t);
            if !g(gauge.start - 1) || !g(gauge.end) {
                return false;
            }
            let accepted = gauge.clone().filter(|&t| g(t)).count();
            match kind {
                "october" if accepted < 24 => return false,
                "direct" if !(start..end).all(|t| visible(self.signals, 3, t)) => return false,
                "midnight" | "short" if accepted != gauge.len() => return false,
                _ => (),
            }
        }
        self.used[a / 24..b / 24].fill(true);
        self.blocks.push(Block {
            kind,
            fold: fold(station_hold(&self.w.id), y),
            core: start..end,
            mask: a..b,
            gauge,
            era,
        });
        true
    }
    fn choose(&mut self) {
        let held = station_hold(&self.w.id);
        for y in 1980..=2025 {
            let begin = hour(y, 1, 1);
            let stop = hour(y + 1, 1, 1);
            if stop <= self.w.span.start || begin >= self.w.span.end || fold(held, y) == "excluded"
            {
                continue;
            }
            let seed = rank(&self.w.id, &format!("year/{y}")) as usize;
            let mut dates = (begin..stop)
                .step_by(24)
                .map(|t| (rank(&self.w.id, &format!("day/{t}")), t))
                .collect::<Vec<_>>();
            dates.sort_unstable();
            // Select the unconditioned daily task first, using availability
            // only. Keep the September/October reset separate from it.
            let n = [3, 7, 30][seed % 3];
            for &(_, t) in &dates {
                if t <= hour(y, 10, 2) && t + (n + 1) * 24 >= hour(y, 9, 29) {
                    continue;
                }
                if self.place(y, "outage", t, n, 0) {
                    break;
                }
            }
            self.place(y, "october", hour(y, 9, 30), 2, 0);
            for q in 0..4 {
                let a = hour(y, 1 + 3 * q, 1);
                let b = if q == 3 { stop } else { hour(y, 4 + 3 * q, 1) };
                let quarter = dates
                    .iter()
                    .map(|x| x.1)
                    .filter(|&t| t >= a && t < b)
                    .collect::<Vec<_>>();
                for wet in [true, false] {
                    for &t in &quarter {
                        let total = self.signals[15].get(t / 24);
                        if (total > 0.) == wet && self.place(y, "midnight", t, 1, 0) {
                            break;
                        }
                    }
                }
                let width = [1, 2, 5, 6, 12][(seed % 5 + q as usize) % 5];
                for &t in &quarter {
                    if self.place(y, "short", t, 1, width) {
                        break;
                    }
                }
                if self.w.id == DIRECT {
                    // Extra days at the one direct station. Stratify on the
                    // visible daily control, never on the hidden hourly shape.
                    for wet in [true, false] {
                        let mut taken = 0;
                        for &t in &quarter {
                            if (self.signals[15].get(t / 24) > 0.) == wet
                                && self.place(y, "direct", t, 1, 0)
                            {
                                taken += 1;
                                if taken == if wet { 6 } else { 2 } {
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        }
        self.blocks.sort_by_key(|b| b.mask.start);
    }
}

#[derive(Default)]
struct Key {
    block: Vec<i32>,
    t: Vec<i32>,
    field: Vec<&'static str>,
    mm: Vec<f64>,
    qc: Vec<&'static str>,
}
fn save(path: String, mut df: DataFrame) -> Result<()> {
    ParquetWriter::new(File::create(path)?)
        .set_parallel(false)
        .finish(&mut df)?;
    Ok(())
}
fn grade_name(grade: u8) -> Result<&'static str> {
    Ok(match grade {
        3 => "V",
        2 => "C",
        1 => "E",
        _ => bail!("ungraded label"),
    })
}
impl Key {
    fn write(self, folder: &str, station: usize) -> Result<()> {
        if self.t.is_empty() {
            return Ok(());
        }
        save(
            format!("{folder}/{station}.parquet"),
            df!(
                "block"=>self.block,"t"=>self.t,"field"=>self.field,"mm"=>self.mm,"qc"=>self.qc
            )?,
        )
    }
    fn push(&mut self, b: i32, t: usize, k: usize, x: f64, grade: u8) -> Result<()> {
        self.block.push(b);
        self.t.push(t as i32);
        self.field.push(LABELS[k]);
        self.mm.push(x);
        self.qc.push(grade_name(grade)?);
        Ok(())
    }
}

fn write_panel(sid: usize, p: Plan<'_>) -> Result<()> {
    let w = p.w;
    let mut channels = Vec::new();
    for (k, &idx) in SERIES.iter().enumerate() {
        let values = ticks(k, &w.span)
            .map(|t| {
                let x = p.signals[idx].get(source(k, t));
                x.is_finite().then(|| {
                    if k == 0 {
                        (x - 32.) * 5. / 9.
                    } else {
                        x * 25.4
                    }
                })
            })
            .collect::<Vec<_>>();
        channels.push(values);
    }
    let mut dev = Key::default();
    let mut reserve = Key::default();
    let mut log = String::new();
    let mut scored = [0usize; 3];
    let mut guards = [0usize; 4];
    let mut prev = 0;
    ensure!(p.blocks.len() < 10000);
    for (number, b) in p.blocks.iter().enumerate() {
        let block = (sid * 10000 + number + 1) as i32;
        ensure!(b.mask.start > prev && b.mask.end <= w.span.end && b.fold != "excluded");
        prev = b.mask.end;
        let key = if b.fold == "development" {
            &mut dev
        } else {
            &mut reserve
        };
        let before = key.t.len();
        for k in 0..4 {
            if k % 2 == 0 && b.kind != "outage" {
                continue;
            }
            let hidden = if k == 1 { &b.gauge } else { &b.mask };
            for t in ticks(k, hidden) {
                let j = if k == 2 {
                    t / 24 - w.span.start.div_ceil(24)
                } else {
                    t - w.span.start
                };
                if let Some(x) = channels[k][j].take() {
                    let score = k != 0 && b.core.contains(&t) && !(k == 3 && b.kind == "short");
                    if score {
                        let flag = p.signals[SERIES[k]].grades[source(k, t)];
                        key.push(block, t, k, x, flag)?;
                        scored[k - 1] += 1;
                    } else {
                        guards[k] += 1
                    }
                }
            }
        }
        ensure!(key.t.len() > before, "empty block {}", w.id);
        writeln!(
            log,
            "{block},{},{},{},{},{},{},{},{},{},{},{}",
            w.id,
            b.fold,
            b.kind,
            b.core.start,
            b.core.end,
            b.mask.start,
            b.mask.end,
            b.gauge.start,
            b.gauge.end,
            b.era,
            w.strict
        )?;
    }
    let mut audit = String::new();
    for (k, ch) in channels.iter().enumerate() {
        let retained = ch.iter().flatten().count();
        let count = if k == 0 { 0 } else { scored[k - 1] };
        ensure!(w.expected[k] == retained + count + guards[k]);
        writeln!(
            audit,
            "{},{},{},{retained},{count},{}",
            w.id, LABELS[k], w.expected[k], guards[k]
        )?;
    }
    ensure!(dev.t.len() + reserve.t.len() == scored.iter().sum::<usize>());
    let id = w.id.as_str();
    let h = w.span.clone().map(|x| x as i32).collect::<Vec<_>>();
    let d = ticks(2, &w.span).map(|x| x as i32).collect::<Vec<_>>();
    let mut series = channels.into_iter();
    let temp = series.next().unwrap();
    let gauge = series.next().unwrap();
    let daily = series.next().unwrap();
    let direct = series.next().unwrap();
    // Suppress flags on masked inputs and natural gaps alike.
    let flags = |k: usize, values: &[Option<f64>]| -> Result<Vec<Option<&'static str>>> {
        ticks(k, &w.span)
            .zip(values)
            .map(|(t, v)| {
                v.map(|_| grade_name(p.signals[SERIES[k]].grades[source(k, t)]))
                    .transpose()
            })
            .collect()
    };
    let gauge_qc = flags(1, &gauge)?;
    let daily_qc = flags(2, &daily)?;
    let direct_qc = flags(3, &direct)?;
    let hours = df!(
        "id"=>vec![id;h.len()],"t"=>h,"temp_c"=>temp,"gauge_mm"=>gauge,
        "gauge_qc"=>gauge_qc,"direct_mm"=>direct,"direct_qc"=>direct_qc
    )?;
    let days = df!("id"=>vec![id;d.len()],"t"=>d,"daily_mm"=>daily,"daily_qc"=>daily_qc)?;
    save(format!("hourly/{sid}.parquet"), hours)?;
    save(format!("daily/{sid}.parquet"), days)?;
    dev.write("dev", sid)?;
    reserve.write("sealed", sid)?;
    fs::write(format!("blocks/{sid}.csv"), log)?;
    fs::write(format!("validation/{sid}.csv"), audit)?;
    Ok(())
}

pub fn run() -> Result<()> {
    let sites = roster()?;
    let windows = fs::read_to_string("windows")?
        .lines()
        .map(Window::parse)
        .collect::<Result<Vec<_>>>()?;
    ensure!(windows.len() == 652);
    for dir in ["hourly", "daily", "blocks", "dev", "sealed", "validation"] {
        fs::create_dir(dir)?
    }
    windows
        .par_iter()
        .enumerate()
        .try_for_each(|(i, w)| -> Result<()> {
            let s = sites.get(&w.id).context("unknown site")?;
            ensure!(w.span.start >= s.hours.start && w.span.end <= s.hours.end);
            let mut data: Vec<Signal> = (0..CHANNELS.len()).map(|_| Signal::default()).collect();
            load(s, &mut data)?;
            for k in SERIES {
                data[k].apply_range(k);
                if !data[k].v.is_empty() {
                    data[k]
                        .v
                        .truncate(if k == 15 { s.days.end } else { s.hours.end });
                }
            }
            let mut p = Plan::new(w, &data)?;
            p.choose();
            write_panel(i + 1, p).with_context(|| w.id.clone())
        })?;
    println!(
        "masked {} sites on {} workers",
        windows.len(),
        rayon::current_num_threads()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn time_and_folds() {
        assert_eq!(hour(2026, 1, 1), H);
        assert_eq!(hour(2020, 3, 1) - hour(2020, 2, 28), 48);
        assert_eq!(source(3, H - 1), H);
        assert_eq!(ticks(2, &(1..73)).collect::<Vec<_>>(), [24, 48]);
        assert_eq!(fold(true, 2021), "excluded");
        assert_eq!(fold(false, 2022), "time");
        assert_eq!(fold(true, 2018), "station");
        assert_eq!(fold(true, 2022), "both");
        assert!(!station_hold(DIRECT));
    }
    #[test]
    fn outage_ignores_rain_magnitude() {
        let a = hour(2008, 1, 1);
        let b = hour(2009, 1, 1);
        let w = Window {
            id: "test".into(),
            span: a..b,
            era: a..b,
            strict: false,
            expected: [b - a, b - a, (b - a) / 24, 0],
        };
        let mut data: Vec<Signal> = (0..CHANNELS.len()).map(|_| Signal::default()).collect();
        for k in [0, 1, 15] {
            data[k].v = vec![0.; b]
        }
        let mut start = None;
        for x in [0., 1.] {
            data[15].v.fill(x);
            let mut plan = Plan::new(&w, &data).unwrap();
            plan.choose();
            let o = plan.blocks.iter().find(|b| b.kind == "outage").unwrap();
            assert_eq!(o.mask.start + 24, o.core.start);
            assert_eq!(o.mask.end, o.core.end + 24);
            assert_eq!(*start.get_or_insert(o.core.start), o.core.start);
            assert!(
                plan.blocks
                    .windows(2)
                    .all(|b| b[0].mask.end < b[1].mask.start)
            );
            assert!(
                plan.blocks
                    .iter()
                    .any(|b| b.kind == "october" && b.gauge.contains(&hour(2008, 10, 1)))
            );
        }
    }
}
