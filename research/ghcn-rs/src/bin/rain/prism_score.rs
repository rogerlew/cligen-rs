//! Paired diagnostics on complete PRISM days and the common hourly masks.
use super::*;
use prism::{METHODS, Source};

type Sites<'a> = &'a [(&'a str, Vec<Vec<Sample>>)];

fn audit(out: &mut impl Write, sites: Sites<'_>, days: &[Vec<prism::Day>]) -> Result<()> {
    writeln!(
        out,
        "station,covered,visible,hidden,natural,edge_hidden,complete_visible_days,days_with_gaps,conflicts,days_with_natural_gaps,partial_eval_days,whole_eval_days,train_gauge_mm,train_grid_mm,ratio,corrected_conflicts"
    )?;
    for ((id, methods), station) in sites.iter().zip(days) {
        let mut hidden = vec![0; station.len()];
        for r in &methods[0] {
            hidden[prism::label(r.hour)] += 1;
        }
        let mut counts = [0usize; 10];
        for (d, n) in station.iter().zip(hidden) {
            ensure!(n <= d.missing);
            counts[0] += d.end - d.start - d.missing;
            counts[1] += n;
            counts[2] += d.missing - n;
            if d.end - d.start != 24 {
                counts[3] += n;
            } else if d.missing == 0 {
                counts[4] += 1;
            } else {
                counts[5] += 1;
                counts[6] += usize::from(d.grid.is_some_and(|grid| d.observed > grid + 1e-8));
                counts[if d.missing > n {
                    7
                } else if n < 24 {
                    8
                } else {
                    9
                }] += 1;
            }
        }
        ensure!(counts[4] + counts[5] == 1095 && counts[5] == counts[7] + counts[8] + counts[9]);
        write!(out, "{id},{}", station[0].grid.is_some())?;
        for n in counts {
            write!(out, ",{n}")?;
        }
        if let Some((gauge, grid)) = prism::calibration(station)? {
            let ratio = gauge / grid;
            let conflicts = station
                .iter()
                .filter(|d| {
                    d.end - d.start == 24
                        && d.missing > 0
                        && d.grid.is_some_and(|mm| d.observed > mm * ratio + 1e-8)
                })
                .count();
            writeln!(out, ",{gauge:.5},{grid:.5},{ratio:.10},{conflicts}")?;
        } else {
            writeln!(out, ",,,,")?;
        }
    }
    Ok(())
}

fn daily(out: &mut impl Write, sites: Sites<'_>, days: &[Vec<prism::Day>]) -> Result<()> {
    writeln!(
        out,
        "group,method,days,hidden_hours,observed_mm,estimated_mm,bias_mm,mae_mm,rmse_mm"
    )?;
    for (j, method) in METHODS.iter().enumerate() {
        let mut sums = [[0.; 6]; 3];
        for ((_, m), station) in sites.iter().zip(days) {
            if station[0].grid.is_none() {
                continue;
            }
            for rows in m[j].chunk_by(|a, b| prism::label(a.hour) == prism::label(b.hour)) {
                let day = &station[prism::label(rows[0].hour)];
                // A natural gap has no reference amount. Reject the whole day.
                if day.end - day.start != 24 || day.missing != rows.len() {
                    continue;
                }
                let y = day.observed + rows.iter().map(|r| r.y).sum::<f64>();
                let x = day.observed + rows.iter().map(|r| r.x).sum::<f64>();
                if j == 1 {
                    ensure!((x - day.grid.unwrap().max(day.observed)).abs() < 1e-8);
                }
                for i in [0, if rows.len() == 24 { 2 } else { 1 }] {
                    let delta = [1., rows.len() as f64, y, x, (x - y).abs(), (x - y).powi(2)];
                    for (sum, value) in sums[i].iter_mut().zip(delta) {
                        *sum += value;
                    }
                }
            }
        }
        for (name, [n, h, y, x, abs, sq]) in ["all", "partial", "whole"].into_iter().zip(sums) {
            ensure!(n > 0.);
            writeln!(
                out,
                "{name},{method},{n},{h},{y:.6},{x:.6},{:.8},{:.8},{:.8}",
                (x - y) / n,
                abs / n,
                (sq / n).sqrt()
            )?;
        }
    }
    Ok(())
}

pub(super) fn report(inputs: &Path, cohort: &Cohort, action: &str, sites: Sites<'_>) -> Result<()> {
    let source = Source::load(inputs, cohort)?;
    ensure!(sites.len() == 50 && sites.iter().map(|(_, m)| m[0].len()).sum::<usize>() == 57553);
    let mut out = BufWriter::new(std::io::stdout().lock());
    if matches!(action, "audit" | "daily") {
        let days = sites
            .par_iter()
            .map(|(id, _)| source.days(inputs, cohort, id))
            .collect::<Result<Vec<_>>>()?;
        if action == "audit" {
            audit(&mut out, sites, &days)?;
        } else {
            daily(&mut out, sites, &days)?;
        }
    } else {
        match action {
            "events" => out.write_all(events::HEADER.as_bytes())?,
            "score" => writeln!(out, "{HEADER}")?,
            "blocks" => writeln!(out, "{}", HEADER.replacen("station", "hours", 1))?,
            _ => bail!("unknown PRISM diagnostic"),
        }
        for (j, method) in METHODS.iter().enumerate() {
            let mut covered = Stats::default();
            let mut total = Stats::default();
            let mut spells = events::Stats::default();
            let mut blocks = BTreeMap::<usize, Stats>::new();
            for (id, m) in sites {
                let included = source.covered(id);
                if action == "events" {
                    if included {
                        let s = events::Stats::from_station(&m[j]);
                        out.write_all(s.line(id, method).as_bytes())?;
                        spells.merge(s);
                    }
                    continue;
                }
                let mut station = Stats::default();
                for &r in &m[j] {
                    let f = Forecast {
                        mm: r.x,
                        p: r.p,
                        n: r.n,
                    };
                    if action == "score" {
                        station.add(r.y, f);
                    } else if included {
                        blocks.entry(r.width).or_default().add(r.y, f);
                    }
                }
                if action == "score" {
                    if included {
                        covered.merge(&station);
                    }
                    total.merge(&station);
                    station.report(&mut out, id, method)?;
                }
            }
            match action {
                "events" => out.write_all(spells.line("covered", method).as_bytes())?,
                "blocks" => {
                    ensure!(blocks.len() == 5);
                    for (h, mut group) in blocks {
                        group.report(&mut out, &h.to_string(), method)?;
                    }
                }
                _ => {
                    covered.report(&mut out, "covered", method)?;
                    total.report(&mut out, "pooled", method)?;
                }
            }
        }
    }
    out.flush()?;
    Ok(())
}
