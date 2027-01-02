const fs = require("node:fs");
const geo = require("geo-tz");
const ids = new Set(fs.readFileSync('selected.csv','utf8').trim().split('\n').slice(1));
console.log("station,offset_hours");
for(const row of fs.readFileSync('stations.csv','utf8').trim().split('\n').slice(1)){
  const [id,lat,lon] = row.split(',');
  if (!ids.delete(id)) continue;
  const offsets = new Set(geo.find(+lat,+lon).map(timeZone => {
    const fmt = new Intl.DateTimeFormat("en-US",{timeZone,timeZoneName:"longOffset"});
    return fmt.formatToParts(new Date(Date.UTC(2025,0,15))).find(p=>p.type==="timeZoneName").value;
  }));
  const [value] = offsets;
  if (offsets.size===1 && /^GMT-\d\d:00$/.test(value)) console.log(id+','+Number(value.slice(3,6)));
}
if (ids.size) throw Error("missing locations");
