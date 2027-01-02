#!/bin/sh
# WGS84 queries, one 3DEP value per point along each station pair.
set -eu
test "$#" -eq 3 || exit 2
network=$1
vrt=$2
out=$3
mkdir "$out"
awk -F, 'NR>1 {for (i=0;i<=4;i++) printf "%.8f %.8f\n",$8+($10-$8)*i/4,$9+($11-$9)*i/4}' "$network" > "$out/points"
gdallocationinfo -wgs84 -valonly -E -field_sep , "$vrt" < "$out/points" > "$out/samples"
test "$(wc -l < "$out/points")" -eq "$(wc -l < "$out/samples")"
awk -F, 'BEGIN{print "target,donor,meters,eligible,accepted,original,expanded,barrier_m"}
NR==FNR{if(FNR>1)pair[FNR-1]=$1","$2","$3","$4","$5","$6","$7;next}
{group=int((FNR-1)/5)+1; pos=(FNR-1)%5
 if(pos==0){bad=0;high=-500}
 if(NF!=3 || $3 !~ /^[-+]?[0-9]+([.][0-9]+)?([Ee][-+]?[0-9]+)?$/ || $3+0 < -500 || $3+0 > 7000)bad=1
 if(pos==0)start=$3+0
 if(pos>0&&pos<4&&$3+0>high)high=$3+0
 if(pos==4){edge=start>$3+0?start:$3+0
 print pair[group]","(bad?"NA":sprintf("%.0f",high>edge?high-edge:0))}}' "$network" "$out/samples" > "$out/edges.csv"
