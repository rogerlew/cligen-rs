# QP1 frozen protocol · 2026-12-31 · 26544c49

Evaluate storage precision on every [QP0](../20261231-quantized-parquet/package.md)
input. Preserve that population and the [preflight counts](../20261231-quantized-parquet/artifacts/counts.csv).
Repeat native preflight and verify hashes before running. Fixed local
standard hour = UTC start + station offset, Gregorian 1996–2025 within
each station span. Exercise [leap and endpoint fixtures](../20261231-station-explorer-refresh/artifacts/boundaries.csv).
All valid slots contribute, including partial first and last periods.
Complete dates require all 24 hours, complete months and years require
all their dates. Count original reports independently of assembled slots.

QP0 already examined these records. This is engineering verification on
known data. No new independent climate or hydrological validation is
claimed. Use the first SHA-256 byte of the exact E2 key (network, hyphen,
station with colons changed to hyphens), modulo 5. Reserve remainder 0
for confirmation. Run selection on remainders 1–4 and save the decision
before opening confirmation results. No learned parameters or tuning.
If confirmation fails, report it and reopen development separately.

## Acceptance and comparison

Freeze these engineering error limits per valid hour before testing.
They are storage budgets, independent of sensor or model accuracy.

| Quantity | Maximum absolute error |
|---|---:|
| Air and dew point | 0.10 °C each |
| RH | 0.20 percentage points |
| Rain | 0.05 mm |
| Solar energy | 18,000 J/m² (5 W/m² averaged for one hour) |
| Wind speed | 0.10 m/s |
| Bearing | 0.704° circular |

Use a strict greater-than comparison for overrides. Preserve every air
temperature sign (negative, zero, positive), all observed dew-above-air
pairs exactly, and introduce none. Preserve rain, solar and speed
positive slots, all mask and grade information and the entire set of
maximum rain hours on each wet day (ties included, equality on original
binary64 values). Require daily depth and energy closure within 1e-9 mm
and MJ/m² respectively. Report wind, wet and near-zero errors (|T| ≤ 1°C),
maximum and mean absolute errors, lost and gained ties, overrides,
compressed column charges, and file sizes by network. Check the exact
path for losslessness. A failed invariant disqualifies an arm.

Use QP0 fixed as reference. All new arms use a piecewise temperature
scale with an exact zero code inside the daily range. Test two dew
representations, hourly upper bound at decoded air within the daily
dew range (bounded) and a nonnegative depression relative to decoded
air using an extra daily FLOAT maximum depression (depression).
For each, test linear versus square-root companding on rain and solar
weights. Normalize the code or its square to the daily total. No other
candidate changes. Retain QP0 RH, speed and bearing encodings. Track
the pre-override failures. On any error above budget or support/peak
change store the affected day and channel in binary64. Air and dew
share an override. Keep original source inconsistencies explicit.
Use one unsigned mask byte followed by 24 little-endian doubles per
overridden channel in channel order. Empty binary means no override.
Use canonical zero padding for invalid hours and replaced Q8 arrays.

All arms use the same station partitions and Zstd 3 writer as QP0.
Compare actual summed complete file bytes, including metadata, daily
controls, quality columns and exception payload. Among passing profiles
within 0.5% of the smallest development total, prefer bounded then linear
for implementation simplicity. Use only the selected arm on confirmation.
Compare final bytes against QP0 fixed and matched exact controls.
Publish golden input/code/output fixtures computed independently,
including negative examples. Require cross-reader validation and
independent review before finalizing the research decision.
