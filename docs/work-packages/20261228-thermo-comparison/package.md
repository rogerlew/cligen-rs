# Blind daily temperature and humidity comparison

Start at `7ca9f3c` on feat/ghcn. Compare local WEPPCLIFF 2.1.1 MICE
and PHIGI independently with the already-frozen Rust D forecasts.
Use development data only. Follow the [dispatch protocol](../20261228-ghcnh-imputation/benchmark-dispatch.md).
No comparator predictions or implementation information go to model
developers. Never retune from the external results.

## Before external runs

Use the 2019–2021 Gregorian local standard calendar at the 18 development
stations with direct Td support. T14 and H9 apply at 15 covered sites.
At three sites outside PRISM use T13 with the frozen H13 mixture of H6
and H9 from their resolved dew points. Apply the original masked anchor
rule. No new fits. All prior validation windows remain retired.

Use every completely masked local day with 24 distinct accepted hourly
temperature, RH, dew point and precipitation reports. This preserves the
daily protocol's precipitation screen while adding simultaneous moisture
truth. Among 634 complete T, RH and Td days, 19 lack complete rain.
Freeze 615 identical cases for all three outcomes and all systems.
There are 529 covered and 86 outside cases. Weight days equally and
score daily extrema and mean direct Td in °C with prediction minus
observation bias, MAE and RMSE. The public interface supports daily
dew point as the common humidity outcome. There is no RH comparison.

The original hourly axis is [341888,368192) from 1980-01-01 UTC.
Each station gets all 1,096 local dates including February 29, 2020.
A daily station field is blank if any required hour is hidden, absent
or outside the axis. Never extend station support. Include no RH or
target aliases in external inputs. Supply complete ERA5 rain, shortwave
radiation, wind speed and direction with station metadata. Validate
end-of-hour ERA5 rain against the prior cache, using temperature and
wind at hour start. Rust uses more predictors, including neighboring
stations and target-variable grids that can incorporate station inputs.
This compares systems, not equal-input methods. The cases informed
native development and do not measure independent generalization.

Require 18 full chronological output calendars, finite values for
every target and at least 98% visible agreement within 0.3 °C for each
station and channel. Reject duplicates, missing targets, unrecognized
fields and mismatched keys. Time up to ten concurrent station processes
separately by method, with a 300-second limit per station. Report
batch wall time, station median and nearest-rank p95 and scoring time
separately. Validate aggregate receipts with one-use keyed attestation.
Use independent fresh agents for synthetic checks and each real
attempt. Route only through the one-shot coordinator. Use a new
request digest and opaque ID for every retry.

Independent reviewer `humidity_review` checked the case construction,
scoring and release logic. We added a distinct-key assertion, explicit
regular file checks, finite-sample RMSE bounds, and corrected a synthetic
test that left an old aggregate in place. The reviewer checked the
changes. Valid replay, shifted and missing dates, bad values, invalid
metric bounds and failed authentication were tested before dispatch.
