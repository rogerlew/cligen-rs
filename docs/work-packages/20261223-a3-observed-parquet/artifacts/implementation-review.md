# A3 implementation review

Two independent read-only agents reviewed the working tree on 2026-12-23.
The input reviewer exercised the CLI and inspected the generator seam.
The output reviewer exercised all six examples, checked the emitted quality
reports against the local schemas and reviewed readback and publication.
Both reviewed the corrections again and reported no remaining material
findings. The implementation owner ran the repository gates.

| Finding | Resolution and verification |
|---|---|
| Serde accepted positional target coordinates and a map spelling of station. A tagged key could shadow a role. | Require named coordinates or the scalar station choice and string role keys. The schema/resolver test covers both invalid locations and duplicate keys. The reviewer repeated the probes after rebuilding. |
| An impossible I5 burn could consume billions of RNG draws before rejection. A partial final year lacked column and row context. | Enforce the A3 limit of 99,999 at validation, reuse the normalized binding selection and identify the last physical date and row. The input reviewer confirmed both sides of the limit and the ten malformed sources. |
| Replacing the donor record length with −1 yielded a header outside the published schema. | Check donor years, geometry, station identity and wind/ET flag at A3 resolution. The bad-donor regression uses that edit. |
| Standalone readback accepted contradictory saturation diagnostics and weak header constraints. | Check the count ordering and method, final year, nonnegative record length, header digest, flags and exact widening of donor arrays. Tampered counters, header and provenance versions fail readback. |
| A failed backup removal after commit could report a failed transaction even though all files were published. | Define the commit point at the last install. Warn on retained backups. Avoid a second walk of the same destinations. A late missing stage forces rollback of replaced and newly created files. |
| Disabled quality can leave an older sidecar. | Preserve opt-out behavior and document run-ID checks and recovery in the CLI guide. |
