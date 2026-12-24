# A4b-STOCH pre-access decisions, 2026-12-24 UTC

Use the unmodified pilot.json. Keep all three sites in development. Only
open fit dates for New Meadows and Mt Wilson now. First qualify New
Meadows 1984 (366 labels) on the PRISM Explorer 800 m SI daily service
with interpolation off. Request one calendar year per operation, next
both sites together. Record the daily releaseDate inventory for the same
seven fields. Pin source cells with the NAD83 grid and tie rule in
WEPPpy 5cadfcc7e, wepppy/climates/prism/_bulk_protocol.py. Use AN81d
through 2020, retaining any field-specific release information.

Independently use University of Idaho gridMET native aggregate NetCDF
subsets via public THREDDS following WEPPpy 5cadfcc7e thredds.py, nearest
center within 1/48 degree on each axis. Keep the file's packing, units,
centers and daily labels. Use a dedicated study producer on fresh inputs
with MetPy 1.6.2 and verify the unfloored calculation independently. No
prepared project caches. Preserve exact zeros for screening. Reject
invalid values at partition level under the draft specification.
Fit only 1981–2010. Do not access 2011–2020 until sealing development
fits. Apply the unchanged protocol to Fish Springs only after development,
sealing its fit separately. Never request any other station or period.

Checked A9a exposure-manifest-v1, confirmation-metadata-selection-v1 and
A9c exposure-union-v1. Reserved USCRN identities and earlier Daymet
campaigns are different products. The pilot uses fresh PRISM and gridMET
objects for development only. Do not access any reserved weather.
Use source date identity, ordered unique records and reported missing
flags. Retain raw responses and companions privately outside Git.
[PRISM terms](https://prism.oregonstate.edu/terms/) allow data reuse with
credit. Credit the [PRISM Group, Oregon State University](https://prism.oregonstate.edu/)
and [John Abatzoglou, gridMET](https://doi.org/10.1002/joc.3413) with
the date of access as described in the [gridMET terms](https://developers.google.com/earth-engine/datasets/catalog/IDAHO_EPSCOR_GRIDMET#terms-of-use).
