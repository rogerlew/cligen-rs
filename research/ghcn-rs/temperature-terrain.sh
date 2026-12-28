#!/bin/bash
# Elevation, local gradient vector and 1-km topographic position from 3DEP.
set -eu
sites=$1
edges=$2
vrt=$3
work=$4
mkdir -p "$work"
awk -F, 'FNR==1{next}NR==FNR{print $1,$2,$3;next}{print $2,$4,$5}' "$sites" "$edges" | LC_ALL=C sort -u -k1,1 > "$work/locations"
awk '{x=$3;y=$2;printf "%.8f %.8f\n",x,y;for(k=1;k<=2;k++){r=(k==1?90:1000);for(j=0;j<8;j++){a=j*atan2(0,-1)/4;printf "%.8f %.8f\n",x+r*cos(a)/(111320*cos(y*atan2(0,-1)/180)),y+r*sin(a)/111320}}}' "$work/locations" >"$work/points"
gdallocationinfo -wgs84 -valonly -E -field_sep , "$vrt" < "$work/points" > "$work/samples"
awk 'NR==FNR{id[NR]=$1;n=NR;next}
{split($0,row,",");j=(FNR-1)%17;v=row[3]+0;z[j]=v; good[j]=(row[3]~/^[-+]?[0-9]+([.][0-9]+)?([Ee][-+]?[0-9]+)?$/ && v>=-500 && v<7000)}
j==16{
  cnt=0;sum=0;for(i=9;i<=16;i++)if(good[i]){cnt++;sum+=z[i]}
  ok=(good[0]&&good[1]&&good[3]&&good[5]&&good[7]&&cnt>=4)
  printf "%s,%d,%.6f,%.6f,%.3f\n",id[++k],ok,ok?(z[1]-z[5])/180:0,ok?(z[3]-z[7])/180:0,ok?z[0]-sum/cnt:0
} END{if(k!=n||FNR!=n*17)exit 1}' "$work/locations" "$work/samples" >"$work/topography"
