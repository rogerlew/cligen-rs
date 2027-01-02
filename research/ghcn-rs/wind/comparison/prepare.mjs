// Bind the shared coordinator to a closed wind-only receipt.
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
const dir=process.argv[2];
const base=fileURLToPath(new URL('../../thermo-comparison/',import.meta.url));
function bind(file,replacements) {
 let text=fs.readFileSync(base+file,'utf8');
 for(const [from,to] of replacements){
  const next=text.replace(from,to);
  assert.notEqual(next,text,String(from));
  text=next;
 }
 fs.writeFileSync(dir+'/'+file,text);
}
const counts=[/sites:18,days:615/g,'sites:169,days:7641,direction_days:7598'];
const units=[/units:'C'/g,"units:'m_s_degrees'"];
const header=['date,tmin_c,tmax_c,td_c,rh_pct','date,wind_ms,wind_deg'];
for(const file of ['enter','blackbox.sb']) fs.copyFileSync(base+file,dir+'/'+file);
fs.copyFileSync(new URL('score.sql',import.meta.url),dir+'/score.sql');
bind('coordinator.mjs',[counts,units,
 ['ids.length===18','ids.length===169'],
 ['7ca9f3cbde427d893c1d10f852c5fc4b14e36048','2dd85eedcb266d0818e479079e95ec6222d3d998'],
 [/fields:.*/,"fields:['wind_ms','wind_deg'],predictors:['masked daily scalar speed and resultant direction','station metadata','ERA5 daily Tmin Tmax dew point solar precipitation'],"],
 ['(times[8]+times[9])/2','times[84]'],['times[17]','times[160]'],
 ['assert.equal(score.status,0);',`if(score.status===31)status="input_invalid";
    if(score.status===32)status="run_failed";
    if(score.status===33)status="scoring_failed";
    assert.equal(score.status,0);`]]);
bind('gate.mjs',[
 ['tmin_c tmax_c td_c','direction_days wind_ms wind_deg'],
 ['r.sites===18','r.sites===169'],['r.days===615','r.days===7641 && r.direction_days===7598 && req.direction_days===7598'],
 ['timeout_ms*2','timeout_ms*17'],["req.units,'C'","req.units,'m_s_degrees'"],
 ['for (const x of [r.tmin_c,r.tmax_c,r.td_c])','for (const [x,n,max] of [[r.wind_ms,7641,100],[r.wind_deg,7598,180]])'],
 ['x.rmse<200','x.rmse<=max'],['Math.sqrt(r.days)','Math.sqrt(n)'],['<=200*x.mae','<=max*x.mae']]);
bind('scorer.mjs',[header,['length,18','length,169'],['length===5','length===3'],
 ["stdio:['pipe','ignore','ignore']","stdio:['pipe','ignore','pipe']"],
 ['assert.equal(result.status,0);',`if(result.status!==0){
    const reason=String(result.stderr);
    if(reason.includes("bad forecasts"))process.exit(30);
    if(reason.includes("calendar or units"))process.exit(31);
    if(reason.includes("incomplete predictions"))process.exit(32);
    process.exit(33);
 }`]]);
bind('test.mjs',[counts,units,['tmin_c:metric,tmax_c:metric,td_c:metric','wind_ms:metric,wind_deg:metric'],
 [/td_c/g,'wind_deg'],['tmax_c','wind_ms'],[/615/g,'7641'],['900000','6000000']]);
bind('synthetic.mjs',[counts,units,header,['[date,lo,hi,td]','[date,,,,,,s,d]'],
 [/return \[date,lo.*/,"return [date,s||'3',d||'270'].join(',');"],
 [/valid.replace\(\/,.*$/m,"valid.replace(/,.+$/gm,',-1,500')]){"]]);
