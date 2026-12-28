// Scorer-only process. Its one-use signing key arrives via stdin after
// comparator workers exit. The private directory is outside each sandbox.
import fs from 'node:fs';
import {spawnSync} from 'node:child_process';
import {sign,digest} from './gate.mjs';
import assert from 'node:assert/strict';
const [id,ms]=process.argv.slice(2);
const file=fs.readFileSync(id+'.request');
const req=JSON.parse(file);
const output=process.cwd()+'/'+id+'.out';
assert.equal(digest(fs.readFileSync('data/truth.parquet')),req.truth);
assert.equal(digest(fs.readFileSync('data/keys.csv')),req.keys);
assert.equal(digest(fs.readFileSync('data/masked.parquet')),req.masked);
assert.equal(fs.readdirSync(output).length,18);
for(const s of fs.readdirSync(output)){
  assert(/^US[A-Z0-9]{9}$/.test(s));
  const f=output+'/'+s+'/predictions.csv';
  assert(fs.lstatSync(output+"/"+s).isDirectory());
  assert.deepEqual(fs.readdirSync(output+"/"+s),["predictions.csv"]);
  const stat=fs.lstatSync(f);
  assert(stat.isFile() && stat.nlink===1 && stat.size>0 && stat.size<2000000);
  const lines=fs.readFileSync(f,'utf8').trimEnd().split(/\r?\n/);
  const dates=fs.readFileSync('data/bundle/'+s+'/daily.csv','utf8').trimEnd().split(/\r?\n/);
  assert.equal(lines.shift(),'date,tmin_c,tmax_c,td_c,rh_pct');
  assert.equal(lines.length,1096);
  assert(lines.every((line,i)=>line.split(',').length===5 && line.split(',')[0]===dates[i+1].split(',')[0]));
}
const sql=fs.readFileSync('score.sql','utf8').replaceAll('@OUT@',output).replaceAll('@FILE@',output+'/stats.json');
const result=spawnSync('duckdb',['-no-agent','-batch','-bail','-csv',':memory:'],{cwd:'data',input:sql,stdio:['pipe','ignore','ignore'],timeout:30000});
assert.equal(result.status,0);
const aggregate=JSON.parse(fs.readFileSync(output+'/stats.json','utf8'));
const text=JSON.stringify({version:1,request_sha256:digest(file),method:req.method,status:'ok',...aggregate,elapsed_ms:Number(ms)});
fs.writeFileSync(id+'.sealed',JSON.stringify([text,sign(fs.readFileSync(0),text)]),{flag:'wx',mode:0o600});
