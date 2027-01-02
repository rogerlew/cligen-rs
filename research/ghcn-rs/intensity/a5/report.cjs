// Run in A5/raw. The generated document has no runtime dependencies.
const fs = require('node:fs')
const {execFileSync} = require('node:child_process')
const read = file => fs.readFileSync(file, 'utf8')
const csv = file => JSON.parse(execFileSync('duckdb',['-json','-c',`FROM '${file}.csv'`],{encoding:'utf8'}))
const stations = csv('stations'), metrics = csv('metrics'), wins = csv('wins')
const samples = {}
for (const model of ['mx','both']) {
  for (const line of read(model+'.samples').trim().split('\n')) {
    const [id,m,d,values] = line.split('|')
    const key = [id,m,d].join('|')
    const nums = values.split(',').map(Number)
    if (nums.length!==512 || nums.some((v,i)=> !(v>0 && v<=1) || v<nums[i-1])) throw Error(key)
    const row = samples[key] ??= {}
    if (row[model]) throw Error('duplicate '+key)
    row[model] = nums.map(v=>Math.round(v*1e6))
  }
}
const n = stations.reduce((a,s)=>a+s.matched,0)
if(stations.length!==143 || metrics.find(r=>r.panel==='all').n!==n) throw Error('station coverage')
if (Object.keys(samples).length!==128 || Object.values(samples).some(s=>!s.mx || !s.both)) throw Error("missing scenario")
const examples=JSON.parse(read("examples.json"))
const data = JSON.stringify({stations,metrics,wins,samples,examples}).replaceAll('<','\\u003c')
const html = read(__dirname+'/template.html')
process.stdout.write(html.replace('/*EVIDENCE*/',()=>data))
