const fs=require('node:fs'),geo=require('geo-tz'),assert=require('node:assert/strict');
const rows=fs.readFileSync(process.argv[2],'utf8').trim().split('\n').map(l=>l.split(' '));
assert.equal(rows.length,169);
console.log('station,lat,lon,elevation_m,offset_hours,zone');
for(const [id,y,x,z] of rows) {
 const zones=geo.find(+y,+x);
 const offsets=zones.map(timeZone=>{
 const fmt=new Intl.DateTimeFormat('en-US',{timeZone,timeZoneName:'longOffset'});
 const winter=[2019,2020,2021].map(year=>fmt.formatToParts(new Date(Date.UTC(year,0,15))).find(p=>p.type==='timeZoneName').value);
 assert.equal(new Set(winter).size,1);
 assert(/^GMT-\d\d:00$/.test(winter[0]));
 return +winter[0].slice(3,6);
 });
 assert.equal(new Set(offsets).size,1);
 console.log([id,y,x,z,offsets[0],zones[0]].join(','));
}
