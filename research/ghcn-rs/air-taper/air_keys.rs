//! Independent decoder for the five locked sparse air forecasts.
use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
};
fn main() -> io::Result<()> {
    let base = PathBuf::from(env::args().nth(1).unwrap());
    let sites = fs::read_to_string(env::args().nth(2).unwrap())?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    for site in sites.lines().skip(1) {
        let id = site.split(',').next().unwrap();
        assert!(id.len() == 11 && id.chars().all(|c| c.is_ascii_alphanumeric()));
        let series =
            [13, 14, 15, 16, 17].map(|k| fs::read(base.join(format!("V{k}/{id}"))).unwrap());
        let n = series[0].len();
        assert!(n.is_multiple_of(12) && series.iter().all(|s| s.len() == n));
        for j in (0..n).step_by(12) {
            let key = &series[0][j..j + 4];
            let i = u32::from_le_bytes(key.try_into().unwrap());
            assert!((131504..157808).contains(&i));
            let mut t = [0.; 5];
            for (v, y) in series.iter().zip(&mut t) {
                assert_eq!(&v[j..j + 4], key);
                *y = f64::from_le_bytes(v[j + 4..j + 12].try_into().unwrap());
                assert!(y.is_finite());
            }
            writeln!(
                out,
                r#"{{"station":"{id}","idx":{},"t":{t:?}}}"#,
                i - 131504
            )?;
        }
    }
    out.flush()
}
