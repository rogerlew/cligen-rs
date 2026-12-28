#!/bin/bash
set -euo pipefail
# From the work directory. Bilinear sampling along north-referenced geodetic
# rays using local radii of curvature, then 24 bearings on a 1 km ring.
awk 'BEGIN{pi=atan2(0,-1)}
function point(r,d){a=d*pi/180;printf "%.9f %.9f\n",x+r*sin(a)/east,y+r*cos(a)/north}
{y=$2;x=$3;lat=y*pi/180;f=1-0.00669438*sin(lat)^2
 east=pi/180*6378137*cos(lat)/sqrt(f);north=pi/180*6335439.327/(f*sqrt(f))
 point(0,0);for(i=0;i<72;i++)for(j=1;j<=10;j++)point(30*j,5*i)
 for(i=0;i<24;i++)point(1000,i*15)}' land > coords
gdallocationinfo -wgs84 -r bilinear -valonly -E -field_sep , "$1" <coords >samples
test "$(wc -l < samples)" -eq 126650
awk -F, 'NR==FNR{split($0,p," ");x[NR]=p[1];y[NR]=p[2];next}
{if(($1-x[FNR])^2+($2-y[FNR])^2>1e-12)exit 2;print ($3==""?"nan":$3)}' coords samples >elevation
