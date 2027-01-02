use super::*;
fn stamp(s: &str) -> Result<i32> {
    ensure!((s.len() == 10 || s.len() == 12) && s.bytes().all(|b| b.is_ascii_digit()));
    let day = NaiveDate::from_ymd_opt(s[..4].parse()?, s[4..6].parse()?, s[6..8].parse()?)
        .context("bad date")?;
    let h: i32 = s[8..10].parse()?;
    let m: i32 = if s.len() == 12 { s[10..].parse()? } else { 0 };
    ensure!(h < 24 && m < 60);
    Ok((day - epoch()).num_days() as i32 * 1440 + 60 * h + m)
}
fn units(x: &str, scale: f64) -> Result<i32> {
    let v = x.parse::<f64>()? * scale;
    ensure!(
        v.is_finite() && v.abs() < 1e7 && (v.round() - v).abs() < 1e-6,
        "invalid precision {x}"
    );
    Ok(v.round() as i32)
}
fn unzip(path: &Path) -> Result<String> {
    let result = Command::new("unzip")
        .arg("-p")
        .arg(path)
        .arg("produkt*")
        .output()?;
    ensure!(result.status.success(), "bad zip {path:?}");
    Ok(String::from_utf8(result.stdout)?)
}
fn dwd_row(r: &[&str], data: &mut Data) -> Result<()> {
    ensure!(r.len() == 9 && r[8] == "eor");
    let start = stamp(r[1])?;
    let stop = stamp(r[2])?;
    ensure!(start >= 0 && stop >= start && stop < HOURS as i32 * 60);
    let p = units(r[4], 100.)?;
    let v = if p < 0 {
        MISSING
    } else if r[3] != "3" || (p > 0 && (start != stop || r[7] == "2")) {
        QC
    } else {
        p
    };
    // Inclusive minute-end labels. Index zero 00:00 belongs to the previous year.
    for x in &mut data.rain[(start - 1).max(0) as usize..stop as usize] {
        ensure!(*x == ABSENT, "overlapping DWD minutes {start} {stop}");
        *x = v;
    }
    Ok(())
}
fn german(root: &Path, site: &str, files: &[String]) -> Result<Data> {
    let f: Vec<_> = site.split_whitespace().collect();
    let id = f[0];
    let number = id.parse::<u32>()?.to_string();
    let mut d = Data::new(Gauge {
        id: format!("DE{id}"),
        network: "DWD".into(),
        state: "DE".into(),
        lat: f[1].parse()?,
        lon: f[2].parse()?,
        offset: 1,
    });
    let mut count = 0;
    for file in files.iter().filter(|s| s.split('_').nth(2) == Some(id)) {
        count += 1;
        let text = unzip(&root.join("data").join(file))?;
        let mut lines = text.lines();
        let header = lines.next().context("empty")?;
        let air = file.starts_with("stundenwerte_");
        if air {
            ensure!(header.contains("QN_9;TT_TU;RF_TU"));
        } else {
            ensure!(
                header
                    .contains("MESS_DATUM_BEGINN;MESS_DATUM_ENDE;QN;RS_01;RTH_01;RWH_01;RS_IND_01")
            );
        }
        for line in lines {
            let row: Vec<_> = line.split(';').map(str::trim).collect();
            ensure!(row[0] == number);
            if air {
                ensure!(row.len() == 6);
                let t = stamp(row[1])? / 60;
                if !(0..HOURS as i32).contains(&t) {
                    continue;
                }
                let v = units(row[3], 10.)?;
                if matches!(row[2], "3" | "10") && (-900..=600).contains(&v) {
                    ensure!(d.temp[t as usize] == UNKNOWN);
                    d.temp[t as usize] = v;
                }
            } else {
                dwd_row(&row, &mut d).with_context(|| format!("{file}: {line}"))?;
            }
        }
    }
    ensure!(count == 85, "{id} files {count}");
    Ok(d)
}
type StationFiles = BTreeMap<String, Vec<(String, usize)>>;
fn us_files(root: &Path) -> Result<StationFiles> {
    let mut groups: StationFiles = BTreeMap::new();
    for line in fs::read_to_string(root.join("manifest"))?.lines() {
        let p: Vec<_> = line.split_whitespace().collect();
        ensure!(p.len() == 3 && p[1].starts_with("CRNS0101-05-") && p[1][12..16] == *p[0]);
        groups
            .entry(p[1][17..].to_owned())
            .or_default()
            .push((p[1].to_owned(), p[2].parse()?));
    }
    Ok(groups)
}
pub fn inventory(base: &Path, out: &Path, de: bool) -> Result<()> {
    let root = base.join(if de { "dwd" } else { "noaa" });
    let lines: Vec<String> = if de {
        let urls = fs::read_to_string(root.join("urls"))?;
        let files: Vec<_> = urls
            .lines()
            .map(|s| s.rsplit('/').next().unwrap().to_owned())
            .collect();
        let dest = fs::read_to_string(root.join("selected"))?;
        dest.lines()
            .collect::<Vec<_>>()
            .par_iter()
            .map(|site| german(&root, site, &files)?.save(out))
            .collect::<Result<_>>()?
    } else {
        let groups = us_files(&root)?;
        let meta = fs::read_to_string(root.join("stations.tsv"))?;
        let list: Vec<_> = groups.into_iter().collect();
        list.par_iter()
            .map(|(name, files)| {
                american(&root, name, files, &meta)
                    .with_context(|| name.clone())?
                    .save(out)
            })
            .collect::<Result<_>>()?
    };
    let header = "station,network,state,lat,lon,offset,minutes,slots,accepted,absent,missing,qc,hours,wet,air,months,years,first,stop";
    fs::write(
        out.join("inventory.csv"),
        format!("{header}\n{}\n", lines.join("\n")),
    )?;
    Ok(())
}

fn us_stamp(s: &str) -> Result<i32> {
    let b = s.as_bytes();
    ensure!(b.len() == 13 && b[8] == b' ');
    let num = |i: usize| -> Result<u32> {
        ensure!(b[i].is_ascii_digit() && b[i + 1].is_ascii_digit());
        Ok(u32::from(b[i] - b'0') * 10 + u32::from(b[i + 1] - b'0'))
    };
    let date = NaiveDate::from_ymd_opt((num(0)? * 100 + num(2)?) as i32, num(4)?, num(6)?)
        .context("NOAA date")?;
    let (h, m) = (num(9)?, num(11)?);
    ensure!(h < 24 && m < 60 && m % 5 == 0);
    Ok((date - epoch()).num_days() as i32 * 1440 + (h * 60 + m) as i32)
}
/// Each five-minute timestamp has already passed the duplicate check.
#[derive(Default, Clone, Copy)]
struct AirHour {
    samples: u8,
    minimum: i32,
}
impl AirHour {
    fn record(&mut self, temp: i32) {
        let t = if (-900..=600).contains(&temp) {
            temp
        } else {
            UNKNOWN
        };
        self.minimum = if self.samples == 0 {
            t
        } else {
            self.minimum.min(t)
        };
        self.samples += 1;
    }
    fn complete(self) -> i32 {
        if self.samples == 12 {
            self.minimum
        } else {
            UNKNOWN
        }
    }
}

fn american(root: &Path, name: &str, files: &[(String, usize)], meta: &str) -> Result<Data> {
    let mut record: Option<Data> = None;
    let mut samples = vec![AirHour::default(); HOURS];
    for (filename, bytes) in files {
        let raw = Command::new("gzip")
            .arg("-dc")
            .arg(root.join(format!("{filename}.gz")))
            .output()?;
        ensure!(
            raw.status.success() && raw.stdout.len() == *bytes,
            "missing or truncated {filename}"
        );
        let text = std::str::from_utf8(&raw.stdout)?;
        let year: i32 = filename[12..16].parse()?;
        let lo = (date(year, 1, 1) - epoch()).num_days() as i32 * 1440;
        let hi = (date(year + 1, 1, 1) - epoch()).num_days() as i32 * 1440;
        for line in text.lines() {
            ensure!(line.len() == 134 && line.is_ascii(), "malformed {filename}");
            let t = us_stamp(&line[6..19])?;
            let local = us_stamp(&line[20..33])?;
            ensure!(
                t > lo && t <= hi && (local - t) % 60 == 0,
                "{filename} invalid UTC or LST"
            );
            let offset = (local - t) / 60;
            let id = &line[..5];
            let lat: f64 = line[49..56].trim().parse()?;
            let lon: f64 = line[41..48].trim().parse()?;
            if record.is_none() {
                let m = meta
                    .lines()
                    .find(|l| l.split('\t').next() == Some(id))
                    .context(format!("metadata {id}"))?;
                let m: Vec<_> = m.split('\t').collect();
                ensure!(m[2] == &name[..2] && (-10..=-5).contains(&offset));
                let network = if m[1] == "US" { m[14] } else { "Canada" };
                record = Some(Data::new(Gauge {
                    id: format!("US{id}"),
                    lat,
                    lon,
                    offset,
                    state: m[2].into(),
                    network: network.into(),
                }));
            }
            let d = record.as_mut().unwrap();
            ensure!(
                d.site.id[2..] == *id && d.site.offset == offset,
                "WBAN or local offset changed {filename} {id} {offset}"
            );
            ensure!(
                (d.site.lat - lat).abs() < 0.025 && (d.site.lon - lon).abs() < 0.025,
                "position change {filename} {lat} {lon}"
            );
            let i = (t / 5 - 1) as usize;
            ensure!(d.rain[i] == ABSENT, "duplicate US time");
            let p = units(line[65..72].trim(), 10.)?;
            d.rain[i] = if p < 0 { MISSING } else { 10 * p };
            let temp = units(line[57..64].trim(), 10.)?;
            samples[i / 12].record(temp);
        }
    }
    let mut data = record.context("no US files")?;
    for (value, hour) in data.temp.iter_mut().zip(samples) {
        *value = hour.complete();
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn air_minimum_needs_twelve_samples_in_any_order() {
        for low in [-99990, 27, 45] {
            for index in 0..12 {
                let mut h = AirHour::default();
                for i in 0..12 {
                    assert_eq!(h.complete(), UNKNOWN);
                    h.record(if i == index { low } else { 50 });
                }
                assert_eq!(h.complete(), if low < -900 { UNKNOWN } else { low });
            }
        }
    }

    #[test]
    fn endpoints_and_masks() {
        assert_eq!(us_stamp("20190101 0005").unwrap(), 5);
        assert_eq!(us_stamp("20260101 0000").unwrap() as usize, HOURS * 60);
        assert_eq!(
            stamp("202402290000").unwrap(),
            us_stamp("20240229 0000").unwrap()
        );
        assert!(stamp("202302290000").is_err());
        let mut d = Data::new(Gauge {
            id: "test".into(),
            network: "DWD".into(),
            state: "DE".into(),
            offset: 1,
            lat: 0.,
            lon: 0.,
        });
        let mut row = [
            "1",
            "201901010000",
            "201901010059",
            "3",
            "0.00",
            "",
            "",
            "0",
            "eor",
        ];
        dwd_row(&row, &mut d).unwrap();
        assert_eq!(d.rain[58], 0);
        assert_eq!(d.rain[59], ABSENT);
        row[1] = "201901010100";
        row[2] = row[1];
        row[4] = "0.17";
        dwd_row(&row, &mut d).unwrap();
        assert_eq!(d.rain[59], 17);
        assert!(dwd_row(&row, &mut d).is_err());
        row[1] = "201901010101";
        row[2] = "201901010102";
        dwd_row(&row, &mut d).unwrap();
        assert_eq!(&d.rain[60..62], &[QC, QC]);
    }
}
