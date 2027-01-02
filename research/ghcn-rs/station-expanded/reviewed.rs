// Apply the same reviewed UTC hours before fitting targets and donor residuals.
// The original station reports and national donor panels stay untouched.
use super::*;
use std::sync::LazyLock;

struct Review {
    station: String,
    start: usize,
    end: usize,
    bits: u8,
}

fn read_reviews() -> Result<Vec<Review>> {
    let bytes = include_bytes!("sensor-review.csv");
    let mut rows = vec![];
    for row in csv::Reader::from_reader(&bytes[..]).records() {
        let row = row?;
        let start = hour(&row[1], 0)?;
        let end = hour(&row[2], 0)?;
        let bits = row[3].parse()?;
        ensure!(start < end && (1..=7).contains(&bits));
        rows.push(Review {
            station: row[0].to_owned(),
            start,
            end,
            bits,
        });
    }
    Ok(rows)
}

static REVIEWS: LazyLock<Vec<Review>> =
    LazyLock::new(|| read_reviews().expect("invalid embedded sensor review"));

pub(super) fn exclude(station: &str, lo: usize, field: &str, values: &mut [f64]) {
    let bit = match field {
        "temperature" => 1,
        "relative_humidity" => 2,
        "dew_point_temperature" => 4,
        _ => return,
    };
    for r in REVIEWS
        .iter()
        .filter(|r| r.station == station && r.bits & bit != 0)
    {
        let a = r.start.max(lo);
        let b = r.end.min(lo + values.len());
        if a < b {
            values[a - lo..b - lo].fill(f64::NAN);
        }
    }
}

pub(super) fn refit(sites: &[Target]) -> Result<()> {
    let ids = fs::read_to_string("refit/sites")?;
    let requested: std::collections::BTreeSet<_> = ids.lines().collect();
    let selected: Vec<_> = sites
        .iter()
        .filter(|s| requested.contains(s.id.as_str()))
        .collect();
    ensure!(!selected.is_empty() && selected.len() == requested.len());
    selected.par_iter().try_for_each(|s| moist::run(s))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn different_channels_and_window_edges() -> Result<()> {
        let cases = [
            ("USW00013762", "2021-08-25 14:00:00", vec![0, 3, 3, 3, 0]),
            (
                "USW00013802",
                "2019-07-16 22:00:00",
                vec![0, 7, 7, 3, 0, 0, 7],
            ),
            ("USW00053967", "2019-01-21 13:00:00", vec![0, 4, 0]),
            ("USW00053972", "2012-05-01 06:00:00", vec![0, 7, 7, 7, 0]),
            (
                "USW00093984",
                "2012-07-12 04:00:00",
                [vec![0], vec![3; 34], vec![0]].concat(),
            ),
            ("USW00003935", "2019-07-16 22:00:00", vec![0; 7]),
        ];
        for (id, start, want) in cases {
            let lo = hour(start, 0)?;
            for skip in 0..want.len() {
                let mut got = vec![0; want.len() - skip];
                for (i, name) in [
                    "temperature",
                    "relative_humidity",
                    "dew_point_temperature",
                    "precipitation",
                ]
                .iter()
                .enumerate()
                {
                    let mut x = vec![24.; got.len()];
                    exclude(id, lo + skip, name, &mut x);
                    for (b, v) in got.iter_mut().zip(x) {
                        if v.is_nan() {
                            *b |= 1 << i;
                        } else {
                            assert_eq!(v, 24.);
                        }
                    }
                }
                assert_eq!(got, want[skip..]);
            }
        }
        Ok(())
    }
    #[test]
    fn truncates_donor_window() -> Result<()> {
        let mut x = vec![31.; 3];
        exclude(
            "USW00013802",
            hour("2019-06-23 21:00:00", 0)?,
            "temperature",
            &mut x,
        );
        assert_eq!(x[0], 31.);
        assert!(x[1].is_nan() && x[2].is_nan());
        Ok(())
    }
}
