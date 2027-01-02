// Run in A7/raw after scoring. All charts and CSV downloads work offline.
const fs=require('node:fs')
const read=file=>fs.readFileSync(file,'utf8')
const files={}
for(const name of ['metrics','comparisons','stations','inventory','calendar','support','factors','folds']){
 files[name]=read(name+'.csv')
}
const samples={}
function append(model,id,m,d,values){
 const key=[id,m,d].join('|'), q=values.split(',').map(Number)
 if(q.length!==512 || q.some((v,i)=>!(v>0&&v<=1)||v<q[i-1]))throw Error(key)
 const cell=samples[key]??={}
 if(cell[model])throw Error('duplicate '+key)
 cell[model]=q.map(v=>Math.round(v*1e6))
}
for(const row of read('mx.samples').trim().split('\n'))append('MX',...row.split('|'))
for(const row of read('displays.samples').trim().split('\n'))append(...row.split('|'))
if(Object.keys(samples).length!==128||Object.values(samples).some(s=>!s.MX||!s.Region||!s.Native||!s.Bounds))throw Error('illustrations')
const examples=JSON.parse(read('examples.json'))
const payload=JSON.stringify({files,samples,examples}).replaceAll('<','\\u003c')
const base=read(__dirname+'/../a5/template.html')
const css=base.split('<style>')[1].split('</style>')[0]
const tools=base.slice(base.indexOf('const $=id=>'),base.indexOf('const metric='))
const rng=base.slice(base.indexOf('function ranks('),base.indexOf('function draw()'))
if(!tools||!rng||!css)throw Error('A5 template changed')
process.stdout.write(read(__dirname+'/template.html').replace('/*BASE*/',()=>css)
 .replace('/*TOOLS*/',()=>tools+'\n'+rng)
 .replace('/*DATA*/',()=>payload))
