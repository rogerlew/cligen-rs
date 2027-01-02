// Trusted one-shot coordinator. Run from the private disposable root.
// The fresh runner receives one capability and no benchmark data over HTTP.
import fs from 'node:fs';
import http from 'node:http';
import assert from 'node:assert/strict';
import {randomBytes,randomUUID,createHash} from 'node:crypto';
import {spawn,spawnSync} from 'node:child_process';
import {digest,release} from './gate.mjs';
const [action,method,invocation,expected]=process.argv.slice(2);
process.umask(0o077);
const read=f=>fs.readFileSync(f);
const hash=f=>digest(read(f));
const write=(f,v)=>fs.writeFileSync(f,JSON.stringify(v),{flag:'wx'});
const now=()=>Math.round(performance.now());
const dir=process.cwd();
function tree(root) {
  const sum=createHash('sha256');
  for(const path of fs.readdirSync(root,{recursive:true}).sort()){
    const f=root+'/'+path,stat=fs.lstatSync(f);
    if(stat.isDirectory())continue;
    assert(stat.isFile()||stat.isSymbolicLink());
    sum.update(JSON.stringify([path,stat.mode,stat.isSymbolicLink()?fs.readlinkSync(f):hash(f)]));
  }
  return sum.digest('hex');
}
function identity() {
  return {runtime:tree('runtime'),launcher:hash('enter'),profile:hash('blackbox.sb'),inputs:tree('data/bundle'),
    scorer:digest(['score.sql','scorer.mjs','gate.mjs','coordinator.mjs'].map(hash).join('')),
    keys:hash('data/keys.csv'),masked:hash('data/masked.parquet'),truth:hash('data/truth.parquet'),frozen:hash('data/native.parquet')};
}
const ids=fs.readdirSync('data/bundle').sort();
assert(ids.length===18 && ids.every(s=>/^US[A-Z0-9]{9}$/.test(s)));
if(action==='register'){
  assert(['MICE','PHIGI'].includes(method));
  const id=randomUUID();
  assert.equal(hash(invocation),expected);
  fs.copyFileSync(invocation,id+'.invoke',fs.constants.COPYFILE_EXCL);
  fs.chmodSync(id+'.invoke',0o500);
  const request={id,method,revision:'a82362114d495c7d41c1ff1f18c5853e905b9970',version:'2.1.1',
    base:'7ca9f3cbde427d893c1d10f852c5fc4b14e36048',access:'system',invocation:expected,
    fields:['tmin_c','tmax_c','td_c'],predictors:['masked daily Tmin Tmax Td','station metadata','ERA5 rain solar wind speed and direction'],
    units:'C',clock:'local standard 2019-01-01 through 2021-12-31',seed:20261228,
    sites:18,days:615,workers:10,timeout_ms:300000,...identity()};
  write(id+'.request',request);
  console.log(id,hash(id+'.request'));
  process.exit(0);
}
function runStation(job,timeout) {
  return new Promise(resolve=>{
    const t=now();
    const child=spawn(dir+'/enter',['./invoke'],{cwd:job,stdio:'ignore',detached:true,
      env:{PATH:'/usr/bin:/bin',HOME:job,TMPDIR:job}});
    let expired=false;
    const timer=setTimeout(()=>{expired=true;try{process.kill(-child.pid,'SIGKILL')}catch{}},timeout);
    child.on('error',()=>{clearTimeout(timer);resolve({ok:false,ms:now()-t});});
    child.on('exit',code=>{clearTimeout(timer);resolve({ok:!expired&&code===0,ms:now()-t});});
  });
}
const id=method;
assert(action==='serve'&&/^[a-f0-9-]{36}$/.test(id));
const sha=invocation;
const req=JSON.parse(read(id+'.request'));
assert(req.id===id && hash(id+'.request')===sha);
const token=randomBytes(20).toString('hex');
const socket=dir+'/'+id+'.sock';
const server=http.createServer(async(request,response)=>{
  if(request.url!=='/'+token+'/'+sha || request.method!=='POST'){
    response.writeHead(403).end();return;
  }
  server.close();
  const fail=status=>release(JSON.stringify({version:1,request_sha256:sha,method:req.method,status}),req,sha);
  let receipt, timing;
  const jobs=ids.map((s,i)=>dir+'/job-'+id+'-'+i);
  let status='identity_mismatch';
  try{
    const same=identity();
    for(const k of Object.keys(same))assert.equal(req[k],same[k]);
    assert.equal(hash(id+'.invoke'),req.invocation);
    status='input_invalid';
    const output=dir+'/'+id+'.out';
    fs.mkdirSync(output);
    for(const [i,station] of ids.entries()){
      const src='data/bundle/'+station;
      assert.deepEqual(fs.readdirSync(src).sort(),['daily.csv','site.csv']);
      fs.mkdirSync(jobs[i]);
      fs.mkdirSync(jobs[i]+"/priors");
      fs.copyFileSync("runtime/priors/koppen_priors_v2.json",jobs[i]+"/priors/koppen_priors_v2.json");
      for(const file of ['daily.csv','site.csv','invoke']){
        const from=file==='invoke'?id+'.invoke':src+'/'+file;
        assert(fs.lstatSync(from).isFile());
        fs.copyFileSync(from,jobs[i]+'/'+file);
        assert.equal(hash(from),hash(jobs[i]+'/'+file));
      }
    }
    const start=now();
    status='run_failed';
    let next=0;
    const results=[];
    await Promise.all(Array.from({length:req.workers},async()=>{
      while(next<jobs.length) {
        const i=next++;
        results[i]=await runStation(jobs[i],req.timeout_ms);
      }
    }));
    const elapsed=now()-start;
    const times=results.map(r=>r.ms).sort((a,b)=>a-b);
    assert(times.length===req.sites && times[0]>0 && times.at(-1)<=elapsed+1);
    timing={run:id,workers:req.workers,stations:req.sites,elapsed_ms:elapsed,station_median_ms:(times[8]+times[9])/2,
      station_p95_ms:times[17],score_attempt_ms:null};
    assert(results.every(r=>r.ok));
    status='output_invalid';
    for (const [i,s] of ids.entries()) {
      const f=jobs[i]+'/predictions.csv';
      const stat=fs.lstatSync(f);
      assert(stat.isFile() && stat.nlink===1 && stat.size>0 && stat.size<2000000);
      fs.mkdirSync(output+'/'+s);
      fs.copyFileSync(f,output+'/'+s+'/predictions.csv');
    }
    const key=randomBytes(32);
    const t=now();
    const score=spawnSync(process.execPath,['scorer.mjs',id,String(elapsed)],{input:key,timeout:60000,
      stdio:['pipe','ignore','ignore']});
    timing.score_attempt_ms=now()-t;
    assert.equal(score.status,0);
    status='scoring_failed';
    const [text,sig]=JSON.parse(read(id+'.sealed'));
    receipt=release(text,req,sha,key,sig);
    assert.equal(receipt.elapsed_ms,elapsed);
  }catch{receipt=fail(status);}
  write(id+'.receipt',receipt);
  if(timing)write(id+'.timing',timing);
  for(const job of jobs)fs.rmSync(job,{force:true,recursive:true});
  fs.rmSync(id+'.out',{force:true,recursive:true});
  fs.rmSync(id+'.sealed',{force:true});
  response.writeHead(204).end();
});
server.requestTimeout=0;
server.listen(socket,()=>console.log(token));
