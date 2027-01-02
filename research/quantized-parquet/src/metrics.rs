use crate::codec::*;
use anyhow::{Result, ensure};
pub const HEADER: &str = "network,site,variable,n,abs_sum,max_abs,raw,review,wet_freeze_crossings,new_dew_violation,rain_gt_01,rain_gt_1,rain_days_gt_1,dew_max_excess,dew_gt_01,freeze_from_zero,closure\n";
pub fn score(days: &[Day], net: &str, id: &str) -> Result<String> {
    let mut abs = [0.; 7];
    let mut max = [0.0_f64; 7];
    let mut n = [0_u64; 7];
    let mut raw = [0; 7];
    let mut review = 0;
    let mut freeze = 0;
    let mut dew = 0;
    let (mut over_tenth, mut over_one, mut days_over_one, mut dew_large, mut from_zero) =
        (0u64, 0u64, 0u64, 0u64, 0u64);
    let mut dew_max = 0.0_f64;
    let mut closure = [0.0_f64; 7];
    for d in days {
        let x = expand(d.stats, d.totals, &d.codes);
        let mut large = false;
        for (h, &rain) in x[3].iter().enumerate() {
            if d.masks[0] >> h & 1 == 0 {
                continue;
            }
            review += u64::from(d.flags[3][h] != 0);
            freeze += u64::from(d.x[3][h] > 0. && (x[0][h] < 0.) != (d.x[0][h] < 0.));
            let err = (rain - d.x[3][h]).abs();
            over_tenth += u64::from(err > 0.1);
            over_one += u64::from(err > 1.);
            large |= err > 1.;
            from_zero += u64::from(d.x[3][h] > 0. && d.x[0][h] == 0. && x[0][h] < 0.);
            if d.x[2][h] <= d.x[0][h] {
                let excess = x[2][h] - x[0][h];
                dew_max = dew_max.max(excess);
                dew_large += u64::from(excess > 0.1);
            }
            dew += u64::from(x[2][h] > x[0][h] && d.x[2][h] <= d.x[0][h]);
            for k in 0..7 {
                raw[k] += u64::from(d.flags[0][h] >> k & 1);
                if k == 6 && d.masks[3] >> h & 1 == 0 {
                    continue;
                }
                let mut err = (x[k][h] - d.x[k][h]).abs();
                if k == 6 {
                    err = err.min(360. - err);
                }
                ensure!(err.is_finite() && err >= 0.);
                n[k] += 1;
                abs[k] += err;
                max[k] = max[k].max(err);
                if matches!(k, 3..=5) {
                    ensure!((x[k][h] > 0.) == (d.x[k][h] > 0.));
                }
            }
        }
        days_over_one += u64::from(large);
        for k in [3, 5] {
            let scale = if k == 5 { 1e6 } else { 1. };
            let err = (x[k].iter().sum::<f64>() - d.x[k].iter().sum::<f64>()).abs() / scale;
            ensure!(err < 1e-9);
            closure[k] = closure[k].max(err);
        }
    }
    let mut rows = String::new();
    for k in 0..7 {
        rows.push_str(&format!(
            "{net},{id},{},{},{},{},{},{review},{freeze},{dew},{over_tenth},{over_one},{days_over_one},{dew_max},{dew_large},{from_zero},{}\n",
            NAMES[k], n[k], abs[k], max[k], raw[k], closure[k]
        ));
    }
    Ok(rows)
}
