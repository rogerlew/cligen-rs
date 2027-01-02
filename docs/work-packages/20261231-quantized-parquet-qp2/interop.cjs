// DuckDB exports Parquet bytes in field order. Decode independently of Rust.
const fs = require("node:fs");
const { createInterface } = require("node:readline");
const assert = require("node:assert/strict");
const { decode } = require("../20261231-quantized-parquet-qp1/interop.cjs");
const vectors = require("../20261231-quantized-parquet-qp1/fixtures/golden.json");
async function compare() {
  const data = new Map(), seen = new Set();
  for await (const line of createInterface({input: fs.createReadStream("rows.jsonl")})) {
    const row = JSON.parse(line);
    const {x,tag} = decode(row);
    if (row.station === "0001") {
      const g = vectors.find(g => row.filename.endsWith("/"+g.id+".parquet"));
      seen.add(g.id);
      x.forEach((col,k) => col.forEach((v,h) => {
        const expected = g.decoded[k][h];
        if (expected === null) assert.equal(v,null);
        else assert(Math.abs(expected-v) <= 1e-9);
      }));
      continue;
    }
    const id = row.station;
    if (!data.has(id)) data.set(id, {buf:fs.readFileSync(id.replaceAll(":","-")+".bin"), p:0, days:0});
    const c = data.get(id);
    c.days++;
    const flags = row.flags.map(s=>Buffer.from(s,"hex"));
    for(let h=0;h<24;h++){
      if(!(row.valid_hours & (1<<h))) continue;
      for(const col of x){
        const v=c.buf.readDoubleLE(c.p);
        c.p+=8;
        if(col[h]===null) assert(Number.isNaN(v));
        else assert.equal(v,col[h],id+" "+row.date+" "+h);
      }
      for(const b of flags) assert.equal(c.buf[c.p++],b[h]);
      assert.equal(c.buf[c.p++],tag);
    }
  }
  assert.equal(seen.size,5);
  assert.equal(data.size,4);
  console.log("station,days,hours");
  for(const [id,c] of data){
    assert.equal(c.p,c.buf.length);
    console.log([id,c.days,c.p/66].join(","));
  }
}
compare().catch(e=>{console.error(e); process.exitCode=1});
