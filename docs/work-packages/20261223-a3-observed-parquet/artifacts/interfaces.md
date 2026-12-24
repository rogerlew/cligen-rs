# A3 interface review · 23 December 2026

[Work package](../package.md) · [Revised contract](../../../specifications/SPEC-OBSERVED-PARQUET.md) · [Layout and numerical evidence](preflight.txt)

Three independent reviewers examined cligen-rs `e660cf8` before
implementation. One traced the complete wepppy → cligen-rs → WEPP Forest
path. The others checked humidity calculations and cligen-rs compatibility.
The review used the [pinned adjacent revisions](review.md). Revision 3
addresses the findings in the design. Implementation gates remain open.

## High priority

| Finding and evidence | Resolution and verification required |
|---|---|
| **Archive decoding.** All three inspected files use Snappy. `crates/cligen/Cargo.toml:20` disables default features and enables Arrow and Zstd only. PyArrow readback cannot prove Rust support. | Enable `snap` during implementation and exercise direct arrow-rs reads of original bytes. Retain Zstd output. |
| **Standalone forcing.** The v1 daily fields and station hash omit data read by Forest `src/continuous/driver.rs:272–311,1596` and `src/channel.rs:1272–1274`. CLIGEN and Forest use different names for the first two flags. | Reuse `crates/cligen/src/output.rs:53–109` as the typed header authority. Map flags by position. Bind the forcing location separately from the donor. Test a v2 file with no companion files present. |
| **Separate hourly and daily humidity.** Forest uses scalar TD in `winter.rs:262–277`, `daily_et.rs:93–99` and `uptake.rs:30–43`. The estimated scalar differs from archived gridMET by at least 0.1 °C on 209 of 366 days, including 66 wet days. | Permit an independent mapped scalar alongside either pair. Keep that scalar fixed in paired phase experiments. The gridMET archive example preserves the supplied scalar even if upstream processing limited it. Only RH drives H4. |
| **PRISM pressure.** Two valid endpoint pressures of 500 Pa at 0 and 30 °C imply −225.9348 Pa at 15 °C under linear deficit interpolation. A scalar conversion at the midpoint would reject a dry day. | Prefer supplied TD. If omitted, derive the daily scalar from the endpoint mean pressure. Preserve the specified hourly VPD calculation and reject nonpositive pressure at an actual phase call. This remains a limitation of that interpolation. |
| **PRISM units.** The pinned writer serializes after `df_to_prn` mutates three columns. Metric names survive conversion. | Use the [converted layout](prism-wepppy.yaml) only with that lineage. Keep the [metric layout](prism.yaml) separate. Neither example changes the upstream producer. |
| **Quality schema.** Current `quality-report-s2-m3.schema.json` binds provenance 1. | Version the A3 report envelope for provenance 2 and retain metrics 3. Test both enabled and disabled reports. |

## Other decisions

- `wepppy/nodb/core/climate_build_helpers.py:463–501` can adjust
  radiation after saving the archive. The producer owns preparation
  and shared wind joins. The wepppy reporting export
  (`climate_artifact_export_service.py:74–90`) cannot replace v2.
- Forest `winter.rs:181–211` uses the final smoothed temperature.
  Keep the liquid-water RH to ice-saturation conversion in
  `phase.rs:31–42`. The independent vectors include the freezing boundary.
- The inspected Blackwood archive has 31 days with 0 < P < 0.05 mm.
  Keep typed wet amounts independent of legacy text rounding. Preserve
  PRN and v1 APIs. Test rollback on handled errors without promising
  atomic replacement of several files across a crash.

## Ran

The [preflight command](review.md#ran) reproduced the archive counts,
compression, temperature errors and numerical vectors. The following
synthetic check reproduced the pinned PRISM writer's column conversions
and date-index layout. It exercises the installed writer helper on a
single synthetic row. No retrieved PRISM archive was available.

```sh
PYTHONPATH=/workdir/wepppy /workdir/wepppy/.venv/bin/python -B - <<'PY'
from pathlib import Path
from tempfile import TemporaryDirectory
import pandas as pd
import pyarrow.parquet as pq
from wepppy.climates.cligen import df_to_prn

with TemporaryDirectory() as root:
    frame = pd.DataFrame({
        "date": [pd.Timestamp("2021-12-31")], "ppt(mm)": [25.4],
        "tmax(degc)": [10.], "tmin(degc)": [0.], "tdmean(degc)": [-3.],
        "vpdmin(hPa)": [1.5], "vpdmax(hPa)": [4.],
        "vs(m/s)": [1.2], "th(DegreesClockwisefromnorth)": [195.],
    }).set_index("date")
    frame["date"] = frame.index
    fields = ["ppt(mm)", "tmax(degc)", "tmin(degc)"]
    df_to_prn(frame, Path(root) / "obs.prn", *fields)
    file = Path(root) / "p.parquet"
    frame.to_parquet(file)
    row, = pq.ParquetFile(file).read().to_pylist()
    assert [row[k] for k in fields] == [100., 50., 32.]
    assert row["date"] == row["__index_level_0__"]
    assert [row[k] for k in ["vpdmin(hPa)", "vpdmax(hPa)"]] == [1.5, 4.]
PY
```

The repository baseline gates passed again on the reviewed source
(226 tests passed, 10 ignored). No A3 production code was exercised.
