FILENAME==ARGV[1]{if(FNR>1) sites[$1]=1; next}
FILENAME==ARGV[2]{id=substr($0,1,11);lat[id]=substr($0,13,8)+0;lon[id]=substr($0,22,9)+0;z[id]=substr($0,32,6)+0;next}
BEGIN{CONVFMT="%.10g";OFMT="%.10g";print "station,donor,meters,lat,lon,z"}
$1~/\.temperature$/ && $3>=1000 && $3<=300000 {a=substr($1,1,11);b=substr($2,1,11);if((a in sites)&&a!=b&&n[a]<8&&b in lat&&z[b]>-500){print a","b","$3","lat[b]","lon[b]","z[b];n[a]++}}
