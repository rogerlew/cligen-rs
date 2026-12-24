# A3 interface review · 23 December 2026

[Work package](../package.md) · [Revised contract](../../../specifications/SPEC-OBSERVED-PARQUET.md) · [Producer checks and revisions](review.md)

Three independent reviews of `e660cf8` covered cross-repository
interoperability, humidity calculations and cligen-rs compatibility.
Revision 4 corrects the PRISM routing error recorded in `5107336`.
The design decisions below still require implementation tests.

| Interface | Decision and required verification |
|---|---|
| Producer authority | Trace the active dispatch, producer contract and writer. The [current Prism800m example](prism.yaml) maps metric sources and explicitly proposes deriving H4 extrema from raw daily TD. Remove the converted-unit mapping. |
| Shared wind | Accept the producer's separate watershed wind file with a date mapping. Check both date axes and include both hashes in identity. No upstream merge is required. Preserve the distinction between source and subsequently adjusted weather. |
| VPD availability | The [proposed VPD example](prism-vpd.yaml) requires a future upstream acquisition and cache change. Require both extrema. Reject the current source in VPD mode. Never silently fall back to TD. |
| Compression | The [fresh producer checks](preflight.txt) found Snappy on all four inputs. `crates/cligen/Cargo.toml` enables Arrow and Zstd only. Enable `snap` and exercise Rust reads directly. Keep Zstd output. |
| Standalone forcing | Use `crates/cligen/src/output.rs:53–109` for header fields and map flags by position. Check Forest `src/continuous/driver.rs:272–311,1596` and `src/channel.rs:1272–1274`. Test a v2 file alone with effective forcing location distinct from the donor. |
| Hourly versus scalar humidity | Permit an independent supplied scalar with either pair. Preserve it for existing consumers. Use smoothed hourly temperature for phase and keep the liquid-to-ice conversion in Forest `phase.rs:31–42`. Melt response is expected. ET work is deferred. |
| Pressure validity | At 0 and 30 °C, endpoints with 500 Pa actual pressure give −225.9348 Pa at 15 °C under linear VPD interpolation. If TD is absent derive the scalar from mean endpoint pressure. Reject nonpositive pressure at invoked phase hours. |
| Quality and precision | Version the quality envelope for provenance 2 and retain metrics 3. Verify enabled and disabled reports, sub-PRN wet amounts, compatibility with PRN and v1 and rollback on handled errors. |

The reporting export in wepppy `climate_artifact_export_service.py:74–90`
comes from text. It cannot recover the proposed daily humidity pairs.
Keep the v2 forcing artifact identifiable by schema.
