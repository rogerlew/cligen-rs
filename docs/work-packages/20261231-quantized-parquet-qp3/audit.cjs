// Compare independently built distributions and check the catalog against B5.
const fs = require("node:fs");
const {join} = require("node:path");
const {createHash} = require("node:crypto");
const assert = require("node:assert/strict");
const sha = b => createHash("sha256").update(b).digest("hex");
const read = f => JSON.parse(fs.readFileSync(f));
const prior = fs.readFileSync(join(__dirname,"../20261231-quantized-parquet-qp1/artifacts/comparison.csv"),"utf8")
  .trim().split("\n").slice(1).map(row=>row.split(","));
const q0 = read("intake/catalog.json");
const a = read("distribution/current.json");
assert.deepEqual(a,read("independent/current.json"));
const first = fs.readFileSync(join("distribution",a.catalog));
assert.equal(sha(first),a.release_id);
assert(first.equals(fs.readFileSync(join("independent",a.catalog))));
const catalog = JSON.parse(first);
assert.equal(catalog.contract,"cligen-hourly-catalog-v1");
assert.equal(catalog.schema,"cligen-observed-hourly-v1");
assert.equal(catalog.profile,"q8-fixed24-v1");
assert.equal(catalog.distribution_approved,false);
assert.equal(catalog.stations.length,1729);
const keys = new Set();
for (const [i,s] of catalog.stations.entries()) {
  assert(!keys.has(s.key)); keys.add(s.key);
  const b = q0[i];
  for (const k of ["network","station","offset_hours","latitude","longitude","name","elevation_m"]) assert.equal(s[k],b[k]);
  const epoch = d => Date.parse(d.replace(" ","T")+"Z")/3600000-b.offset_hours;
  assert.equal(s.first_utc_hour,epoch(b.first_local));
  assert.equal(s.end_utc_hour,epoch(b.last_local)+1);
  assert.equal(s.hours,b.span_hours);
  assert.equal(s.first_date,b.first_local.slice(0,10));
  assert.equal(s.last_date,b.last_local.slice(0,10));
  assert.equal(s.dates,1+(Date.parse(s.last_date)-Date.parse(s.first_date))/86400000);
  const files = ["distribution","independent"].map(store=>join(store,"releases",a.release_id,s.path));
  const b1=fs.readFileSync(files[0]);
  assert.equal(sha(b1),s.sha256);
  assert.equal(b1.length,s.bytes);
  assert(b1.equals(fs.readFileSync(files[1])));
  assert.equal(fs.statSync(files[0]).ino,fs.statSync(join("distribution","objects",s.key,"station.parquet")).ino);
}
const csv=["network,stations,dates,hours,exact_dates,parquet_bytes,qp1_bytes,exact_bytes"];
for(const [net,qp1,,exact] of prior){
  const group=catalog.stations.filter(s=>net==="both" || s.network===net);
  const sum=k=>group.reduce((total,s)=>total+s[k],0);
  csv.push([net,group.length,sum("dates"),sum("hours"),sum("exact_dates"),sum("bytes"),qp1,exact].join(","));
}
fs.writeFileSync("comparison.csv",csv.join("\n")+"\n");
for(const name of ["cold","second","warm","verify"]){
  const result=read(name+".json");
  assert.equal(result.release_id,a.release_id);
  assert.equal(result.missing,["cold","second"].includes(name)?1729:0);
  assert.equal(result.publication_needed,result.missing!==0);
  assert.equal(result.exact_dates,168201);
}
const receipt={release_id:a.release_id,implementation:catalog.implementation,
 catalog_bytes:first.length,distribution_bytes:first.length+read("cold.json").file_bytes,
 identical_station_files:keys.size};
fs.writeFileSync("release.json",JSON.stringify(receipt,null,2)+"\n");
console.log(receipt);
