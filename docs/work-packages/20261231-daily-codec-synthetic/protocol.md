# DC0-S · Synthetic resolution screen

Frozen before comparative runs, 2026-12-31 UTC. Research pilot, independent
of the B5 stations and any observed validation panels. A single 60 mm
two-hour input checked the executable, CSV columns and deck compatibility.
Use the CLI from wepp-forest-rs feature/distributed-hillslope-hydrology
at 45e406fc72e142d80d8072e95c5e7e92e6f748bb. Explicit hourly balance,
distributed hydrology, no irrigation. Check upwind and D6 messages.

## Design

Use the branch's Grand Lake example (low severity fire), the same soil
and management with a 30 m uniform 15% slope and the McMinnville road
deck (three elements). Each combination gets eight separately restarted
365-day sequences, year 1, January 1 to December 31, all hours supplied.
Use constant warm air (25/14 °C), 300 langleys/day, 2 m/s from 180° and
10 °C dew point. Copy only the breakpoint header structure from the
midnight fixture. No calendarized observations. No inference to snow,
temperature, mixed phase, storm frequency or observed discharge.

Each sequence crosses six event depths (2, 5, 10, 20, 40 and 65 mm)
with six five-minute profiles. Include a short burst, early and late
peak, interrupted pair, broad rain and a long intermittent event.
Construct integer micrometre depths by largest remainders. Rotate
event order and start times across sequences. One start in the third
day of each ten-day block. Include midnight crossings. Keep the last
five days in the final block. Full continuous runs retain antecedent
effects. No resetting between events. Repetition tests clock alignment
and sequence effects, not independent weather realizations.

## Contrasts and checks

- Compare exact hourly totals spread uniformly in the hour with the
  constructed five-minute series. This measures aggregation sensitivity.
- Against exact hourly, compare 2, 3, 6 and 24 hour means aligned to
  midnight. Separately retain a wet-hour bitmap and daily mass, then
  compare uniform wet hours and relative weights quantized to 4 or 8
  bits. Scale positive weights to each day's maximum, round to nearest,
  minimum code one. Normalize decoded weights to conserve daily volume.
  Keep the exact sparse hourly integer control. Decode serialized
  bytes for every bitmap run. Reject changed wet masks, sums, trailing
  data, incorrect record counts and failed runs.
- Score terminal OFE daily runoff summed over each block, maximum
  reported hourly outlet peak and total sediment leaving per metre.
  Keep every block including zero reference response. Verify dates,
  warm rain received, winter exclusion, finite nonnegative outcomes,
  matching control replays and complete output. No dropped failures.
- Per deck and endpoint report 100 × sum of absolute paired block
  differences divided by sum of reference magnitudes, plus signed bias,
  individual failures, largest absolute error and zero-to-positive cases.
  Undefined when the reference sum is zero. Separate high-depth
  (at least 20 mm) and short-burst cases. Use provisional DC margins
  of 5%, 10%, 10% respectively on each deck as screening criteria only.
  Report maximum block errors even where pooled errors are small.
- Target at least 20× smaller. Measure real annual rain payloads,
  including the header and index. Compare with dense hourly 32-bit
  depths and losslessly compressed Zstandard at level 3. Report each
  denominator, the exact sparse control and the annual byte budget.
  This tests the precipitation channel only. A 20× whole-file win must
  also count all weather, metadata, provenance and quality streams on
  real station files. No extrapolation from constant synthetic weather.

Use identical inputs apart from rainfall delivery within each pairing.
Do not tune a codec to the pilot or substitute it for spatial and temporal
confirmation. Investigate unexpected sensitivities before setting policy.
