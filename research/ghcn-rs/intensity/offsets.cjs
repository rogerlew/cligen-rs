// Data preparation only. Freeze one winter offset across all local dates.
const fs = require('node:fs');
const assert = require('node:assert/strict');
const geo = require('geo-tz');
const ids = new Set(fs.readFileSync('selected.csv','utf8').trim().split('\n').slice(1));
assert.equal(ids.size,202);
console.log('station,offset_hours');
for (const row of fs.readFileSync('stations.csv','utf8').trim().split('\n').slice(1)) {
    const [station, lat, lon] = row.split(',');
    if (!ids.delete(station)) continue;
    const offsets = geo.find(+lat, +lon).map(timeZone => {
        const fmt = new Intl.DateTimeFormat('en-US',{timeZone,timeZoneName:'longOffset'});
        const z = fmt.formatToParts(new Date(Date.UTC(2025,0,15))).find(p=>p.type==='timeZoneName').value;
        assert(/^GMT-\d\d:00$/.test(z));
        return Number(z.slice(3,6));
    });
    assert.equal(new Set(offsets).size,1);
    console.log([station,offsets[0]].join(','));
}
assert.equal(ids.size,0);
