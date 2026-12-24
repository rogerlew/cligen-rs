# K10 execution evidence

## Comparator provenance

Ran from the repository root on Linux x86-64, 2026-12-24 UTC.
Read WEPPpy f98ee473540d97505f26f5352ff203aa6e161d8c, binary lifecycle,
integration comparison and cligen532.json. The deployed 5.323-k10.1
SHA-256 is `119ba1de5bc48757901224c8d6e91022a91bf255a45043a98579199e681aaddc`.
GNU Fortran 13.3.0 (Ubuntu 13.3.0-6ubuntu2~24.04.1) compiled with
`-c -O3 -march=x86-64 -funroll-loops -fno-math-errno -fno-trapping-math -fno-signaling-nans -ffinite-math-only -fno-protect-parens -fno-stack-protector`,
no link flags. This is the deployed comparison only.

For the controlled comparison, extract jimf-cligen532 commit
`f7f337b026dc2eee18e098a3c5de72cd0c601a2e` with git archive to a temporary
directory. Fork cligen.f SHA-256
`35232eb8cc1849a398a417702bb2570e3bd6f73ec274d1c5f0436990aee708ae`.
Used GNU Fortran 13.3.0 (Ubuntu 13.3.0-6ubuntu2~24.04.2),
glibc 2.39 libm.so.6 SHA-256
`9f251faba7797b5ff70da47a84169d1d1d3f31516660f55cf301bb5647222416`.
No change to reference source or original
[golden build](../../20260709-golden-fixture-harness/artifacts/build-provenance.md).

```sh
a=docs/work-packages/20261224-k10-release/artifacts
python "$a/preflight.py"  # pandas and PyArrow
/usr/bin/gfortran -O0 -ffp-contract=off -fprotect-parens -fno-fast-math \
  -I"$tmp/cligen532" "$tmp/cligen532/cligen.f" -o "$tmp/fork"
python "$a/compare.py" "$wepppy" "$tmp/fork"
cargo test --release --locked --test runspec_cli
python "$a/compare.py" "$wepppy" "$tmp/fork" target/release/cligen
```

The first pass reproduced the previously published Linux 6.0.0 comparison
before wiring. Both K10 tests failed on unknown variants at contract freeze
d2f48e3. The second pass checks the new faithful output against verified
6.0.0, both Fortran executables against each other, and two fresh K10
processes against the deployed file with only the appended command marker.
[Receipt](comparison.txt) lists mode, burn, old differing rows, first
zero-based file line index, SHA-256 of deployed file, old file and deployed
bytes after 15 headers including trailer, then K10 file SHA-256.

| Burn | New Meadows old | Mt Wilson old | New Meadows K10 | Mt Wilson K10 |
|---|---:|---:|---:|---:|
| omitted | 0 | 0 | 0 | 0 |
| 0 | 0 | 0 | 0 | 0 |
| 17 | 2292 | 690 | 0 | 0 |
| 12345 | 2243 | 683 | 0 | 0 |
| 99999 | 2256 | 686 | 0 | 0 |

Only field 6 changed in the old comparisons. At 17 the first changes
were January 11 of year 1 and January 1, 1990. Continuous has 11,322
records, PRN 7,670. All ten raw K10 files differ only on the command
header. No daily normalization. CLI examples may report the source QC
retry cap. Preserve these diagnostics. The separate constant-wet-day
mean/maximum issue remains outside this change.

## State and mapping checks

For the independent stream oracle inserted `write(6,*) k1,k2,k3,k4,k5,k6,k7,k8,k9,k10`
and `stop` after fork line 738 in a temporary copy. With the same controlled
build flags ran -r17, -r12345 and -r99999. The ten integer quadruples
per burn are frozen in cbk7.rs. Production uses burn_observed and counts
returned uniforms through randn_observed. The public faithful burn is used
by tap and mode tests. Warmup, ranset (continuous column 9), observed
timepk and transforms are unchanged.

In another temporary copy inserted `write(77,*) transfer(timepk,0)`
after the timepk assignment. The same donor and PRN at 0 and 17 gave
first wet-day binary32 bits 1033743336 and 1026584216. The mapped site and
masked VP examples matched those exact first draws. Each repeated v2
readback agreed on the complete typed rows. Supplied fields and humidity
were unchanged, and K10 counts increased by N relative to the mapped
baseline at that burn. The fork has no mapped reader. No claim of mapped
file parity, wrapper behavior or downstream adoption.

Ran the three [guide examples](../../../cli-guide.md#replay-a-wepppy-burn)
then `python "$a/schemas.py" "$out"` with jsonschema 4.25.1. All six
sidecars passed, all six incorrect RNG substitutions failed. During local
parallel testing two CLI suites collided in the first new replay directory.
The replay now isolates its output by process.
