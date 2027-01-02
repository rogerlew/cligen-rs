use cligen_hourly_parquet::*;
fn main() {
    let day = EncodedDay {
        masks: [1, 1, 0, 0],
        totals: [2., 0.],
        ..Default::default()
    };
    let mut day = day;
    day.codes[Field::Precip as usize][0] = 255;
    let mut samples = Samples::default();
    day.decode_into(&mut samples).unwrap();
    assert_eq!(samples.get(Field::Precip, 0), Some(2.));
    assert_eq!(samples.get(Field::Precip, 1), None);
    #[cfg(feature = "file")]
    file::run()
}
#[cfg(feature = "file")]
mod file;
