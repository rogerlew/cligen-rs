# Meteorological source register

No external library source was consulted for this scaffold. The initial
implementation uses the local Rust stack and independently specified
methods. Record each proposed source **before** reading its implementation.
Start with project metadata and the exact revision's license and notices.
Confirm coverage for the intended files, including any vendored material.
Skip ambiguous, mixed or nonpermissive files. Treat data access terms
separately from software licenses.

| Project and URL | Revision and file scope | SPDX and license evidence | Attribution and notices | Purpose and use | Reviewer and disposition |
| --- | --- | --- | --- | --- | --- |
| [epistat-impute](https://docs.rs/epistat-impute/0.1.0/epistat_impute/) | 0.1.0, upstream c6c6d67058801461e021684ff59a59ac3be20409, public data, options and imputation API | MIT OR Apache-2.0, verified in packaged Cargo.toml and both license files | Copyright 2026 Tobias Kragholm. Use the [MIT terms](https://github.com/tkragholm/epistat/blob/c6c6d67058801461e021684ff59a59ac3be20409/LICENSE-MIT) and retain the notice with redistributed copies. | Pinned Cargo dependency for the [two-part evaluation](epistat-results.md) and [temperature T7 and T9](temperature-results.md), plus [humidity H6](../../20261228-humidity/results.md). No source vendored. | Coordinator verified license, epistat_review checked the scientific integration. |

Permissive examples for review include MIT, BSD-2-Clause, BSD-3-Clause and
Apache-2.0. Link upstream notices and retain applicable obligations for
adapted material. Record whether a source was consulted, adapted or added
as a dependency, and attach tests of units, boundary cases and numerical
accuracy. The external comparator is excluded from this register and from
all implementation research, including forks and translated ports.
