#!/bin/bash
# Salvage successful sibling segments, never count them as a full request.
set -euo pipefail
key=$1
work=partial/$key
mkdir -p "$work/raw-json"
dst="$work/raw-json/$key.json.zst"
: >"$dst.new"
: >"$work/unavailable.new"
completed=""
collect_parts(){
 local file=$1 elements=$2 middle l r
 local -a codes
 if [[ -s $file ]];then
   cat "$file" >>"$dst.new"
   completed="${completed:+$completed,}$elements"
 elif [[ $elements == *,* ]];then
   IFS=, read -ra codes <<< "$elements"
   middle=$((${#codes[@]} / 2))
   l=$(IFS=,;echo "${codes[*]:0:middle}")
   r=$(IFS=,;echo "${codes[*]:middle}")
   collect_parts "$file.l" "$l"
   collect_parts "$file.r" "$r"
 else
   echo "$elements" >>"$work/unavailable.new"
 fi
}
collect_parts "raw-json/$key.json.zst" "$6"
mv "$work/unavailable.new" "$work/unavailable"
[[ -n $completed ]] || exit 0
mv "$dst.new" "$dst"
cd "$work"
# A later retry may recover additional sensors.
echo "$key $2 $3 $4 $5 $completed" >queue
if [[ -s parquet/$3/$key.json ]];then unlink "parquet/$3/$key.json";fi
"$EXE" one "$key" "$2" "$3" "$4" "$5" "$completed"
if [[ -f ../../prune-verified ]];then
 "$EXE" prune-one "$key" "$2" "$3" "$4" "$5" "$completed"
fi
