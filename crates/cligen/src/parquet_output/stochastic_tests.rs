use super::*;
use crate::runspec::RunspecDocument;
#[test]
fn malformed_generated_rows_and_columns() {
    let spec = include_str!(
        "../../../../docs/work-packages/20261224-a4a-stochastic-parquet/artifacts/k10.yaml"
    )
    .replace("station.par", "id106388.par");
    let run = RunspecDocument::parse(&spec)
        .unwrap()
        .resolve(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/new-meadows-id"))
        .unwrap();
    let mut climate = run.generate_stochastic_climate_v2().unwrap();
    let i = climate
        .rows
        .iter()
        .position(|r| matches!(r.humidity,Pair::RhPct{min,max} if min<max))
        .unwrap();
    let original = climate.rows[i].clone();
    let Pair::RhPct { min, max } = original.humidity else {
        panic!()
    };
    let schema = Arc::new(cli_parquet_schema_v2());
    let method = "melodist_h4_v1";
    let b = batch(
        schema.clone(),
        std::slice::from_ref(&original),
        method,
        None,
    )
    .unwrap();
    for (column, value) in [
        (18, None),
        (19, None),
        (20, Some(0.)),
        (21, Some(1.)),
        (19, Some(min / 2.)),
    ] {
        let mut columns = b.columns().to_vec();
        columns[column] = Arc::new(Float64Array::from(vec![value]));
        let damaged = RecordBatch::try_new(schema.clone(), columns).unwrap();
        assert!(decode(&damaged, method, &mut vec![]).is_err());
    }
    assert!(decode(&b, "linear_vpd_v1", &mut vec![]).is_err());
    let path = std::env::temp_dir().join(format!("a4a-reject-{}.cli.parquet", std::process::id()));
    for change in 0..7 {
        let row = &mut climate.rows[i];
        *row = original.clone();
        match change {
            0 => row.source_observed = true,
            1 => {
                row.humidity = Pair::RhPct {
                    min: min * 0.99,
                    max,
                }
            }
            2 => row.fields.day_of_month = 0,
            3 => row.fields.tdew_c += 1e-10,
            4 => row.fields.run_id.clear(),
            5 => row.fields.tmin_c = row.fields.tmax_c + 1.,
            _ => {
                climate.rows.pop();
            }
        }
        write_climate(File::create_new(&path).unwrap(), &climate, None).unwrap();
        assert!(read_stochastic_cli_parquet_v2(&path).is_err(), "{change}");
        fs::remove_file(&path).unwrap();
    }
}
