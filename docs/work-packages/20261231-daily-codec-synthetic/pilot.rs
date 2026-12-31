// Standalone DC0-S experiment. Forest runs as an unmodified external process.
use std::fmt::Write as _;
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    thread,
};
const DAYS: usize = 365;
const MONTHS: [usize; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const SHAPE: [&str; 6] = ["burst", "early", "late", "pair", "broad", "long"];
const DEPTH: [u32; 6] = [2, 5, 10, 20, 40, 65];
const ARMS: [&str; 10] = [
    "fine", "hour", "h2", "h3", "h6", "h24", "mask", "q4", "q8", "exact",
];
const DECKS: [&str; 3] = ["fire", "short", "road"];
fn event(seq: usize, k: usize) -> (usize, u32, usize) {
    let i = (k * 13 + seq * 5) % 36;
    (i / 6, DEPTH[i % 6], (seq * 37 + i * 17) % 288)
}
fn year(seq: usize) -> Vec<u32> {
    let mut rain = vec![0; DAYS * 288];
    for k in 0..36 {
        let (shape, depth, start) = event(seq, k);
        let n = [6, 48, 48, 120, 144, 360][shape];
        let weights: Vec<u64> = (0..n)
            .map(|i| {
                let j = i as u64;
                match shape {
                    0 => [1, 3, 7, 5, 2, 1][i],
                    1 => (48 - j).pow(3),
                    2 => (j + 1).pow(3),
                    3 if i < 18 => 12,
                    3 if i >= 102 => 7,
                    3 => 0,
                    4 => 1,
                    _ => [1, 3, 0, 1, 6, 0, 3, 0, 2, 1][i / 36],
                }
            })
            .collect();
        let total = weights.iter().sum::<u64>();
        let pos = (k * 10 + 2) * 288 + start;
        let slots = &mut rain[pos..pos + n];
        let mut remainders = Vec::new();
        for (i, &w) in weights.iter().enumerate() {
            let amount = w * u64::from(depth * 1000);
            slots[i] = (amount / total) as u32;
            remainders.push((std::cmp::Reverse(amount % total), i));
        }
        remainders.sort_unstable();
        let left = depth * 1000 - slots.iter().sum::<u32>();
        for &(_, i) in &remainders[..left as usize] {
            slots[i] += 1
        }
        assert_eq!(slots.iter().sum::<u32>(), depth * 1000);
    }
    rain
}
fn aggregate(src: &[u32], n: usize) -> Vec<u32> {
    src.chunks_exact(n).map(|v| v.iter().sum()).collect()
}
// 8-byte header and twelve little-endian month offsets. A dry day
// occupies only its 24-bit wet mask. All amounts are integer micrometres.
fn encode(hour: &[u32], bits: u8) -> Vec<u8> {
    let mut out = b"DCS1".to_vec();
    out.extend([bits, 0, 109, 1]);
    out.resize(56, 0);
    let mut days = hour.chunks_exact(24);
    for (m, n) in MONTHS.into_iter().enumerate() {
        let offset = (out.len() as u32).to_le_bytes();
        out[8 + 4 * m..12 + 4 * m].copy_from_slice(&offset);
        for _ in 0..n {
            let day = days.next().unwrap();
            let mask = day
                .iter()
                .enumerate()
                .fold(0u32, |a, (j, &v)| a | ((v > 0) as u32) << j);
            out.extend(&mask.to_le_bytes()[..3]);
            if mask == 0 {
                continue;
            }
            let wet: Vec<u32> = day.iter().copied().filter(|&v| v > 0).collect();
            if bits == 32 {
                for v in wet {
                    out.extend(v.to_le_bytes())
                }
                continue;
            }
            out.extend(wet.iter().sum::<u32>().to_le_bytes());
            if bits == 0 {
                continue;
            }
            let max = *wet.iter().max().unwrap();
            let weights: Vec<u8> = wet
                .iter()
                .map(|&v| ((v * ((1 << bits) - 1) + max / 2) / max).max(1) as u8)
                .collect();
            if bits == 8 {
                out.extend(weights)
            } else {
                for p in weights.chunks(2) {
                    out.push(p[0] | (p.get(1).copied().unwrap_or(0) << 4))
                }
            }
        }
    }
    out
}
fn word(data: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(data[i..i + 4].try_into().unwrap())
}
fn decode(data: &[u8]) -> Vec<f64> {
    assert_eq!(&data[..4], b"DCS1");
    let bits = data[4];
    assert!(matches!(bits, 0 | 4 | 8 | 32));
    assert_eq!(&data[5..8], &[0, 109, 1]);
    let mut i = 56;
    let mut out = vec![0.; 24 * DAYS];
    let mut days = out.chunks_exact_mut(24);
    for (m, n) in MONTHS.into_iter().enumerate() {
        assert_eq!(word(data, 8 + m * 4) as usize, i);
        for _ in 0..n {
            let day = days.next().unwrap();
            let mask = u32::from_le_bytes([data[i], data[i + 1], data[i + 2], 0]);
            i += 3;
            if mask == 0 {
                continue;
            }
            let total = if bits == 32 {
                0.
            } else {
                i += 4;
                word(data, i - 4) as f64
            };
            let mut k = 0;
            for (h, v) in day.iter_mut().enumerate() {
                if mask & (1 << h) == 0 {
                    continue;
                }
                *v = match bits {
                    32 => {
                        i += 4;
                        word(data, i - 4) as f64
                    }
                    8 => {
                        i += 1;
                        data[i - 1] as f64
                    }
                    4 => {
                        let w = data[i + k / 2];
                        ((w >> (4 * (k % 2))) & 15) as f64
                    }
                    _ => 1.,
                };
                k += 1;
            }
            if bits == 4 {
                i += k.div_ceil(2)
            }
            if bits != 32 {
                let sum = day.iter().sum::<f64>();
                for v in day {
                    *v = *v * total / sum;
                }
            }
        }
    }
    assert_eq!(i, data.len());
    out
}
fn forcing(src: &[u32], arm: &str, dir: &Path) -> String {
    let hourly = aggregate(src, 12);
    let amounts: Vec<f64> = match arm {
        "mask" | "q4" | "q8" | "exact" => {
            let bits = match arm {
                "mask" => 0,
                "q4" => 4,
                "q8" => 8,
                _ => 32,
            };
            let bytes = encode(&hourly, bits);
            fs::write(dir.join(format!("{arm}.bin")), &bytes).unwrap();
            let read = decode(&bytes);
            for (a, &b) in hourly.iter().zip(&read) {
                assert_eq!(*a > 0, b > 0.);
                if arm == "exact" {
                    assert_eq!(*a as f64, b);
                }
            }
            read
        }
        "fine" => src.iter().copied().map(f64::from).collect(),
        "hour" => {
            fs::write(
                dir.join("hour.bin"),
                hourly
                    .iter()
                    .flat_map(|x| x.to_le_bytes())
                    .collect::<Vec<_>>(),
            )
            .unwrap();
            hourly.iter().copied().map(f64::from).collect()
        }
        _ => aggregate(&hourly, arm[1..].parse().unwrap())
            .into_iter()
            .map(f64::from)
            .collect(),
    };
    let mut cli=String::from("5.30\n1 1 0\nSynthetic warm DC0-S\nLatitude Longitude Elevation (m) Obs. Years Beginning Year Years Simulated\n45.0 -120.0 1000.0 30 1 1\n");
    for (name, value) in [
        ("max temperature (C)", 25),
        ("min temperature (C)", 14),
        ("solar radiation (Langleys/day)", 300),
        ("precipitation (mm)", 70),
    ] {
        writeln!(
            cli,
            "Observed monthly ave {name}\n{}",
            vec![value.to_string(); 12].join(" ")
        )
        .unwrap();
    }
    cli.push_str("day mon year nbrkpt tmax tmin rad vwind wind tdpt\n                    (C)  (C) (l/d) (m/s) (deg) (C)\n");
    let bins = amounts.len() / DAYS;
    let mut index = 0;
    for (m, n) in MONTHS.into_iter().enumerate() {
        for day in 1..=n {
            let v = &amounts[index * bins..(index + 1) * bins];
            let expected = src[index * 288..(index + 1) * 288].iter().sum::<u32>() as f64;
            assert!((v.iter().sum::<f64>() - expected).abs() < 1e-6);
            index += 1;
            let mut points = Vec::new();
            let mut cum = 0.;
            for (j, &x) in v.iter().enumerate() {
                if x > 0. || (j > 0 && v[j - 1] > 0.) {
                    points.push((j, cum));
                }
                cum += x / 1000.;
            }
            if v[bins - 1] > 0. {
                points.push((bins, cum));
            }
            writeln!(cli, "{day} {} 1 {} 25 14 300 2 180 10", m + 1, points.len()).unwrap();
            for (i, x) in points {
                writeln!(cli, "{:.12} {x:.12}", 24. * i as f64 / bins as f64).unwrap();
            }
        }
    }
    cli
}
fn simulate(forest: &Path, exe: &Path, root: &Path, seq: usize, deck: &str, arm: &str) -> String {
    let dir = root.join(format!("{seq}/{deck}-{arm}"));
    fs::create_dir(&dir).unwrap();
    let input = forest.join(if deck == "road" {
        "diagnostics/hillslopes/roads/mcminnville"
    } else {
        "examples/delicate-game"
    });
    let slope = if deck == "short" {
        fs::write(
            dir.join("p1.slp"),
            "2023.3\n1\n266.2588 372.4 2493.9\n2 30.0\n0.0, 0.15 1.0, 0.15\n",
        )
        .unwrap();
        dir.join("p1.slp")
    } else {
        input.join("p1.slp")
    };
    let run = format!(
        r#"schema = "wepp-forest-hillslope-runfile-v1"
run_name = "DC0-S"
unit_system = "metric"
hillslope_id = 1
years = 1
water_balance = "hourly"
distributed_hydrology = true
[inputs]
management = "{0}/p1.man"
soil = "{0}/p1.sol"
slope = "{1}"
pmetpara = "{0}/pmetpara.txt"
climate = "../{arm}.cli"
[outputs]
format = "parquet"
csv_view = "daily"
"#,
        input.display(),
        slope.display()
    );
    fs::write(dir.join("p1.run.toml"), run).unwrap();
    let result = Command::new(exe)
        .current_dir(&dir)
        .args(["run", "p1.run.toml"])
        .output()
        .unwrap();
    let err = String::from_utf8(result.stderr).unwrap();
    fs::write(dir.join("err"), &err).unwrap();
    fs::write(dir.join("out"), &result.stdout).unwrap();
    assert!(
        result.status.success()
            && err.contains("distributed=upwind")
            && err.contains("drainage=d6"),
        "{dir:?} {err}"
    );
    let raw = String::from_utf8(result.stdout).unwrap();
    let mut rows = raw.lines();
    let head: Vec<_> = rows.next().unwrap().split(',').collect();
    for (i, name) in [
        (3, "precipitation_mm"),
        (4, "runoff_mm"),
        (5, "snow_water_mm"),
        (17, "sed_leave_kg_m"),
        (18, "peak_mm_h"),
    ] {
        assert_eq!(head[i], name);
    }
    let ofes = if deck == "road" { 3 } else { 1 };
    let mut sums = [[0.0_f64; 4]; 36];
    for day in 1..=DAYS {
        for ofe in 1..=ofes {
            let line = rows
                .next()
                .unwrap()
                .split(',')
                .take(19)
                .map(|v| v.parse::<f64>().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(&line[..3], &[ofe as f64, 1., day as f64]);
            if ofe != ofes {
                continue;
            }
            let block = &mut sums[((day - 1) / 10).min(35)];
            assert_eq!(line[5], 0.);
            for j in [3, 4, 17, 18] {
                assert!(
                    line[j].is_finite() && line[j] >= 0.,
                    "{dir:?} {day} {j} {}",
                    line[j]
                );
            }
            block[0] += line[3];
            block[1] += line[4];
            block[2] = block[2].max(line[18]);
            block[3] += line[17];
        }
    }
    assert!(rows.next().is_none());
    let mut summary = String::new();
    for (k, [received, q, p, s]) in sums.into_iter().enumerate() {
        let (shape, mm, start) = event(seq, k);
        assert!(
            (received - mm as f64).abs() < 0.0001,
            "{dir:?} {k} {received} vs {mm}"
        );
        writeln!(
            summary,
            "{deck},{seq},{k},{},{mm},{},{arm},{q},{p},{s}",
            SHAPE[shape],
            start * 5
        )
        .unwrap();
    }
    summary
}
fn main() {
    let args: Vec<PathBuf> = env::args_os().map(PathBuf::from).collect();
    let [_, forest, exe, root] = args.as_slice() else {
        panic!("forest_checkout forest_cli fresh_path")
    };
    fs::create_dir(root).unwrap();
    let mut jobs = Vec::new();
    for seq in 0..8 {
        let dir = root.join(seq.to_string());
        fs::create_dir(&dir).unwrap();
        let src = year(seq);
        for arm in ARMS {
            fs::write(dir.join(format!("{arm}.cli")), forcing(&src, arm, &dir)).unwrap();
            for deck in DECKS {
                jobs.push((seq, deck, arm));
            }
        }
        assert_eq!(
            fs::read(dir.join("hour.cli")).unwrap(),
            fs::read(dir.join("exact.cli")).unwrap()
        );
    }
    let workers = thread::available_parallelism().unwrap().get().min(10);
    let mut table = fs::File::create(root.join("blocks.csv")).unwrap();
    writeln!(
        table,
        "deck,seq,block_id,profile,mm,start_min,arm,runoff,peak,sediment"
    )
    .unwrap();
    for batch in jobs.chunks(workers) {
        thread::scope(|s| {
            let handles = batch
                .iter()
                .map(|&(seq, deck, arm)| {
                    s.spawn(move || simulate(forest, exe, root, seq, deck, arm))
                })
                .collect::<Vec<_>>();
            for h in handles {
                write!(table, "{}", h.join().unwrap()).unwrap();
            }
        });
    }
    for seq in 0..8 {
        for deck in DECKS {
            let raw = |arm: &str| fs::read(root.join(format!("{seq}/{deck}-{arm}/out"))).unwrap();
            assert_eq!(raw("hour"), raw("exact"));
        }
    }
    println!(
        "{} runs, {workers} workers, {} responses",
        jobs.len(),
        jobs.len() * 36
    );
}
