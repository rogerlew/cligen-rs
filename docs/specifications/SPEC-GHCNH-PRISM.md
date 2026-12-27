# Daily PRISM predictors for the Spokane development fixture

The research pilot accepts an optional PRISM Explorer 800 m AN91d CSV for
Spokane 17 SSW. Request the containing cell r302c899 with interpolation off.
Keep the download receipt with the CSV and record its SHA-256 in the output.
The default pilot remains independent of this input.

For each UTC hour start use the grid day containing that hour. The row
labeled D covers [D−1 at noon, D at noon) UTC under the
[PRISM day convention](https://prism.oregonstate.edu/calendar/).
Require 1,097 consecutive labels from 2019-01-01 through 2022-01-01 for the
26,304 hours, including leap day and both partial grid days. Validate the
cell, units, finite values, nonnegative precipitation and ordered extrema.
Reject missing or malformed inputs when enabled.

Append daily total precipitation (mm), Tmin and Tmax (°C) to both hourly
models. The daily values provide context only. Preserve observed values,
station bounds, fixture masks, local aggregation and scoring rules. Evaluate
the change against the unchanged development baseline on the same hours.
PRISM uses station observations. Treat this run as potentially exposed to
the target and exclude it from independent confirmation.
