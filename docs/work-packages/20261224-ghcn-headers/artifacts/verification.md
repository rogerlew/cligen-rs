# GHCN 2026.12 offline qualification

Ran on Linux x86-64, 2026-12-24 UTC. The candidate uses cligen-rs base
`6041eee3f49e4175877747942e11339148afe9ca` and jimf-cligen532 source
`3a88ee67b2648e3dfb48f052a5ecdbdf04d457c9` (parent
`8b9619b68c78f52d3bac778be19dc8436cac7d51`). No network sync or publication.

## Producer

From jimf-cligen532 run `python3 -B -m unittest discover -s test -p 'test_ghcn*.py'`.
The same checks failed on 43 headers before the patch and passed on all
12,704 catalog entries and 12,703 tier copies afterward. Record 1 remains
80 bytes plus LF in all 86 repaired files. Padding at the end of the line
is intentional. The 41 bytes after the original leading space form the
complete display name. The final character of ASN00026058.par, a digit,
previously occupied column 42 and passed the numeric parser.

The SQLite integrity check returned ok and all 12,704 filenames are unique.
The catalog already has the intended descriptions for all 43 repairs. Three
unrelated descriptions omit quotation marks as the catalog builder does.
The SHA-256 of ghcn_stations.db in both versions is
`cca8e03ad060b4c020c46af6e858f62ac7da26b1a9a52a106d36fd6f94684874`.

## Rebuild and verify

Use GNU tar 1.35 and gzip 1.12. Set J to the jimf-cligen532 checkout,
OLD to the July GHCN archive and A to a clean archive directory that
contains the other four collections at their manifest versions. Run
from the cligen-rs topic root with a fresh cache.

```bash
P=docs/work-packages/20261224-ghcn-headers/artifacts
bash "$P/build.sh" "$J" "$A"
cargo build --locked --bin cligen
export CLIGEN_DATA_DIR="$PWD/target/qualified-cache"
target/debug/cligen stations sync --from "$A"
target/debug/cligen stations nearest --collection ghcn-intl --lat=-36.61 --lon=140.71 -n 1 --json
cargo test --locked --test station_collection_conversion -- --ignored --nocapture
FC_OUT="$PWD/target/jimf-test"
(cd "$J/cligen532" && /usr/bin/gfortran-13 -O2 -ffp-contract=off -std=legacy cligen.f -o "$FC_OUT")
python3 "$P/verify.py" "$OLD" "$CLIGEN_DATA_DIR/stations/ghcn-intl/2026.12" target/debug/cligen "$FC_OUT"
```

Two independent builds compared equal with `cmp`. Both produced
`ghcn-intl-2026.12.tar.gz`, 46,934,656 bytes, SHA-256
`4a9599770ad243d506df87e1da16fc6c35fee350b2a5362410469d767b2c309a`.
The original 2026.07 SHA-256 was
`119053deacd1ff8b51cece29bd7e400611ad5da04a1ce72f67ef0fc7274eac21`.
All five collections synced offline. The nearest query returned
ASN00026058.par at 0 km from the new cache with its full name.

[The verifier](verify.py) matched the entire set of 25,414 regular files.
Only 43 all_years entries and their 12 ten-year, 7 twenty-year and 24
thirty-year copies changed. Every byte after the first line is identical.
For each catalog entry, the published v6.0.0 Linux executable also passed
`cligen validate inp.yaml` with the synced file copied to station.par,
continuous mode, begin year 1, length 1 and output wepp.cli. Verified its
SHA-256 against the [release inventory](../../../../release/records/v6.0.0.json).
This tests parsing across the collection. Generation was exercised on
the 43 changed stations.

## Weather output

With no burn and an aligned command echo, all 43 one-year runs matched
byte for byte across the local Rust build and both Fortran comparators,
including the header and 365 daily rows. The [digests](weather-sha256.txt)
use the station filename as a key for the corresponding wepp.cli hash.

- Rust 1.92.0 debug binary SHA-256
  `1286c3f5a57e541cebceb94056d32c00b6cc070d03aed7464177e4f12a6f3ba5`.
- Controlled jimf build with GNU Fortran 13.3.0 (Ubuntu 13.3.0-6ubuntu2~24.04.2)
  and the flags above. The SHA-256 of cligen.f was
  `35232eb8cc1849a398a417702bb2570e3bd6f73ec274d1c5f0436990aee708ae`.
  Running `sha256sum cligen.f *.inc | sha256sum` in cligen532 gave
  `1cad89af433231ea005f4b496a9245f32e056ac264568ff1f4ac8288839ca091`.
  Linked libm.so.6 SHA-256
  `9f251faba7797b5ff70da47a84169d1d1d3f31516660f55cf301bb5647222416`.
  Executable SHA-256
  `5e370e8006c1cc5f631edb43e9ab4f8a544c9c4848c38c4ac9ceef4a3628cc61`.
- A second comparison used WEPPpy's existing Linux 5.323-k10.1 executable,
  from the cligen532.json sidecar at WEPPpy commit
  `f98ee473540d97505f26f5352ff203aa6e161d8c`. Its SHA-256 was
  `119ba1de5bc48757901224c8d6e91022a91bf255a45043a98579199e681aaddc`.
  This was a consumer smoke check. No WEPPpy files changed.

## Gates

`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`
passed. `cargo test` returned 240 passed, 0 failed and 10 ignored.
The separate ignored conversion gate passed on the offline cache.
All 18,119 rows converted, including 12,704 GHCN entries. The test
compared model bits through a JSON round trip, retained 120 negative
zeros and reported aggregate SHA-256
`b22cacbaa71e7c596c394c1f4a4b732bc3a315179ab21c87076983218f430c88`.
No production functions changed.

## 25 December 2026 · public data verification

At cligen-rs 8075208 the manifest points to
[asset 941467208](https://api.github.com/repos/rogerlew/cligen-rs/releases/assets/941467208)
on station-db-2026.07. The producer tests passed at 3a88ee67. Independent
review confirmed identical GHCN source files on merged master 2b3e9837.
The original archive, the new rebuild and the published
payload matched their respective SHA-256 values above.

With a fresh CLIGEN_DATA_DIR and both GH_TOKEN and GITHUB_TOKEN unset,
run `cligen stations sync ghcn-intl`, then repeat the nearest query and
verify.py command above. The downloaded tree matched the offline
2026.12 tree. The nearest query found ASN00026058.par at 0 km. All
25,414 files passed verification against the July archive and all 43
paired weather hashes matched weather-sha256.txt.

The Fortran compiler, flags, sources and executable hashes match the
24 December controlled build above. The linked libm.so.6 SHA-256 was
`9741a2484ff6349e54c4ad74eae707c59f8e3e8b1cc690154b0100bb04dc0bf4`.
The integrated Rust debug binary SHA-256 was
`7daa908aaa4f9b042af8912f6cb125cd5623cb6576bcf55eb6c087f888539ed5`.

The combined five-collection scan converted 18,119 of 18,119 rows,
including all 12,704 GHCN rows, with 120 negative zeros preserved. Its
aggregate SHA-256 was
`da918dffc6a6a06724a80bb1e42c39d8581037ebfe030d3c78906245681821f6`.
This run includes the us-2015 elevation corrections in 2026.07.1. The
earlier offline record above used us-2015 2026.07.
