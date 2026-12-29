#!/bin/bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
export EXE=$2 POLARS_MAX_THREADS=1
export PATH="/opt/homebrew/bin:/usr/local/bin:$PATH"
cd "$1"
mkdir -p raw-json logs
[[ -x $EXE && -s queue ]]
# Interleave slower daily and summary requests with primary weather and auxiliary hours.
awk '{ if ($1 ~ /_HOURLY_1_/) slot=m++*6
       else if ($3=="HOURLY") slot=h++*6+30000
       else {
          slot=other<250 ? 6001+96*other : 30001+15*(other-250)
          other++
       }
       print slot,$0 }' queue | LC_ALL=C sort -n | cut -d' ' -f2- >schedule
cmp <(LC_ALL=C sort queue) <(LC_ALL=C sort schedule)
for pass in 1 2 3;do
 export pass
 if xargs -P "${JOBS:-16}" -n6 /bin/bash "$src/transfer.sh" <schedule;then
   "$EXE" verify
   date -u >verified
   exit 0
 fi
 if [[ ! -d logs ]] || [[ $(df -k . |awk 'NR==2{print $4}') -lt 6291456 ]];then exit 1;fi
 if [[ $pass != 3 ]];then sleep 60;fi
done
exit 1
