#!/bin/bash
# Bind the shared black-box gate to the solar calendar and receipt fields.
set -euo pipefail
b=$1
r=research/ghcn-rs/thermo-comparison
cp "$(dirname "$0")/score.sql" "$b/"
cp "$r"/{enter,blackbox.sb} "$b/"
sed -e 's/ids.length===18/ids.length===27/g;s/sites:18,days:615/sites:27,days:1008/g' \
    -e 's@7ca9f3cbde427d893c1d10f852c5fc4b14e36048@25ec26d6f896e5b99b1b2bdf3a7a11cc57a09e38@' \
    -e "s@fields:.*@fields:['solar_mj'],predictors:['masked daily solar','station metadata','ERA5 temperature extremes dew point rain wind speed and direction'],@" \
    -e "s/units:'C'/units:'MJ_m2_day'/;s/(times\[8\]+times\[9\])\/2/times[13]/;s/times\[17\]/times[25]/" \
    "$r/coordinator.mjs" > "$b/coordinator.mjs"
sed -e "s/tmin_c tmax_c td_c/solar_mj/;s/r.tmin_c,r.tmax_c,r.td_c/r.solar_mj/;s/===18/===27/;s/===615/===1008/;s/'C'/'MJ_m2_day'/;s/timeout_ms\*2/timeout_ms*3/;s/rmse<200/rmse<=60/;s/<=200\*/<=60*/" \
    "$r/gate.mjs" > "$b/gate.mjs"
sed -e 's/length,18/length,27/;s/date,tmin_c,tmax_c,td_c,rh_pct/date,solar_mj/;s/length===5/length===2/' "$r/scorer.mjs" > "$b/scorer.mjs"
sed -e "s/sites:18,days:615/sites:27,days:1008/g;s/units:'C'/units:'MJ_m2_day'/;s/tmin_c:metric,tmax_c:metric,td_c:metric/solar_mj:metric/;s/615/1008/g;s/td_c/solar_mj/g;s/tmax_c/solar_mj/g;s/elapsed_ms:900000/elapsed_ms:1000000/" "$r/test.mjs" > "$b/test.mjs"
sed -e "s/sites:18,days:615/sites:27,days:1008/g;s/units:'C'/units:'MJ_m2_day'/;s/date,tmin_c,tmax_c,td_c,rh_pct/date,solar_mj/;s/const \[date,lo,hi,td\]/const [date,,,,,solar]/;s/return \[date,lo.*/return [date,solar||'10'].join(',');/;s@valid.replace(/,.*@valid.replace(/,.+$/gm,',-1')]){@" "$r/synthetic.mjs" > "$b/synthetic.mjs"
# Preserve the original checks. Release only coarse existing failure codes,
# never private scorer output. Older requests used one code for all rejects.
if [[ ${2:-} == classify ]]; then
  sed -i '' -e "s/stdio:\['pipe','ignore','ignore'\]/stdio:['pipe','ignore','pipe']/" \
    -e '/^assert.equal(result.status,0);/i\
if(result.status!==0){\
 const reason=String(result.stderr);\
 if(reason.includes("bad forecasts"))process.exit(30);\
 if(reason.includes("calendar or units"))process.exit(31);\
 if(reason.includes("incomplete predictions"))process.exit(32);\
 process.exit(33);\
}
' "$b/scorer.mjs"
  sed -i '' '/assert.equal(score.status,0);/i\
    if(score.status===31)status="input_invalid";\
    if(score.status===32)status="run_failed";\
    if(score.status===33)status="scoring_failed";
' "$b/coordinator.mjs"
fi
if [[ ${3:-} == interior ]]; then
  sed -i '' 's/masked daily solar/masked daily solar, only visible 1 through 30 MJ_m2_day/' "$b/coordinator.mjs"
fi
