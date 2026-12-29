#!/bin/bash
# Called with one queue row. Keep successful segments when AWDB times out.
set -euo pipefail
key=$1
freq=$3
dst="raw-json/$key.json.zst"
if [[ -s parquet/$3/$key.json && -s parquet/$3/$key.parquet ]];then
 # A retired response must never trigger another download on resume.
 if [[ -f prune-verified ]];then exec "$EXE" prune-one "$@";fi
 if [[ -s $dst || -s parquet/$3/$key.pruned ]];then exit 0;fi
fi
if [[ $(df -k . |awk 'NR==2{print $4}') -lt 6291456 ]];then
 echo "insufficient space" >&2
 exit 255
fi
base="https://wcc.sc.egov.usda.gov/awdbRestApi/services/v1/data?stationTriplets=$2&duration=$3&beginDate=$4-01-01&endDate=$5-12-31%2023:00&periodRef=END&returnFlags=true&returnSuspectData=true&returnOriginalValues=true"
fetch_elements(){
 local out=$1 elements=$2 failed=0 delay log="logs/$key" midpoint left right
 local -a codes
 [[ ! -s $out ]] || return 0
 IFS=, read -ra codes <<< "$elements"
 for delay in 5 30 90;do
  if [[ -s $out.l || -s $out.r || ( $freq != HOURLY && ${#codes[@]} -gt 10 ) ]];then
   : # Skip expensive parent queries and reuse successful halves after a restart.
  elif curl --fail-with-body -sSL --compressed --connect-timeout 20 --max-time 300 --speed-limit 64 --speed-time 90 -w "%{stderr}%{response_code} %{size_download} %{time_total}\\n" "$base&elements=$elements" 2>"$log" | zstd -q -2 -c >"$out.tmp";then
   mv "$out.tmp" "$out"
   return 0
  elif ! grep -qE '^(000|400|500|502|503|504) ' "$log" || [[ $elements != *,* ]];then
   # The bulk runner retries a single failed sensor on each later pass.
   if [[ -n ${pass:-} ]] && grep -qE '^(400|500) ' "$log";then break;fi
   if [[ $delay != 90 ]];then sleep "$delay";fi
   continue
  fi
  if [[ $elements == *,* ]];then
   midpoint=$((${#codes[@]} / 2))
   left=$(IFS=,;echo "${codes[*]:0:midpoint}")
   right=$(IFS=,;echo "${codes[*]:midpoint}")
   fetch_elements "$out.l" "$left" || failed=1
   fetch_elements "$out.r" "$right" || failed=1
   [[ $failed == 0 ]] || return 1
   cat "$out.l" "$out.r" >"$out.tmp" && mv "$out.tmp" "$out" || return 1
   unlink "$out.l"
   unlink "$out.r"
   return 0
  fi
 done
 echo "$key $elements $out" >> unresolved.log
 return 1
}
if ! fetch_elements "$dst" "$6";then
 echo "fetch_failed $key" >&2
 /bin/bash "$(dirname "$0")/partial.sh" "$@"
 exit 1
fi
"$EXE" one "$@" || { echo "pack_failed $key" >&2;exit 1; }
if [[ -f prune-verified ]];then "$EXE" prune-one "$@";fi
echo "packed $key"
