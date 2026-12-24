# cligen-rs 6.0.1 · 2026-12-24

This release preserves the pinned CLIGEN 5.32.3
model. The faithful profile reproduces all twelve reference climate files
byte for byte. The reference compiler, flags, math library and source hash
are in the golden fixture harness build provenance.

Use `cligen validate inp.yaml` and `cligen run inp.yaml`. The opt-in
observed_parquet_v1 profile maps a single daily weather series with
explicit calendar, location and humidity choices to text and climate
Parquet v2. Existing PRN and continuous defaults remain unchanged.

Use `cligen capabilities --json` to inspect the exact binary. Compare the
result to the adjacent JSON metadata after verifying independent checksums.
This CLI uses YAML. The v2 probe and executable metadata advertise two new profiles.
For continuous and observed PRN use `wepppy_k10_v1` (provenance 3, quality 4).
For mapped input use `observed_parquet_wepppy_k10_v1` (provenance 4, quality 5).
They burn one extra RANDN on stream K10 per iteration, even with QC off.
Omitted burn is zero. To replay a historical run specify the effective burn
and faithful QC. Legacy argv and automatic launcher selection remain outside
the YAML interface. No Forest v2 consumption, hourly
reconstruction or production deployment is implied.

Station collections and PRISM normals are external downloads. Existing
data releases keep their original identities. The included Australian
station archive is a test fixture. The optional full local capture replays
are outside this distribution. See LICENSE, NOTICE and CREDITS.md.
