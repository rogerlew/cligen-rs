# SPEC-US-2027-EVIDENCE · B1 and B2

Research only. [Package](../work-packages/20261224-us-2027-b1-b2/package.md)
scripts produce offline evidence for B3. The catalog and fixed columns in
[SPEC-STATION-DB](SPEC-STATION-DB.md) and [SPEC-PAR](SPEC-PAR.md) govern
identity. Preserve case, raw coordinates, feet and reported years. Convert
feet by 0.3048. Years imply no start or end. Treat ±0.005° in each axis
as a rounding scenario. Report point and footprint relief, including
partial or absent support. Never substitute NED for a product DEM.

Use [SPEC-A10-CORPUS](SPEC-A10-CORPUS.md) and its
[calendar profile](a10-daymet-calendar-profile-v1.json). Keep native day
labels on [1991-01-01, 2021-01-01), no time shifting. Reject wrong dates,
duplicate series keys and undeclared units. Preserve unavailable values
as null with a false mask. Report each field separately and the joint
intersection of rain and both temperatures. A month or year requires
all expected source days for its mask. Report Gregorian completeness
separately for Daymet. No lag across a gap. Wet means >0 mm, with ≥1 mm
sensitivity. Preserve trace flags. No imputation, clipping or flooring.
Compare mm/day, °C, MJ/m²/day and Pa. Keep relative humidity (%) separate
from vapor pressure and deficit. Never infer wet occurrence from normals.

Use geographically grouped fit, calibration and evaluation roles frozen
without weather scores. Exclude known pilot sites from withheld claims.
An independent reference requires documented identity, stationary support,
field coverage and affirmative exclusion from product inputs, including
shared upstream sources. Unknown lineage is ineligible. No reserved USCRN
objects, fitting, evaluation scores or release authority. Record versions,
input hashes, native cells and failures with the evidence.
