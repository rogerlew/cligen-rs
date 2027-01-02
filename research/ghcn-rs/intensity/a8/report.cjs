// Assemble a self-contained A8 report using the A5 report conventions.
// The browser uses pre-integrated storm arrays checked against Rust results.
const fs=require('node:fs')
const read=file=>fs.readFileSync(file,'utf8')
const base=read(__dirname+'/../a5/template.html')
const css=base.split('<style>')[1].split('</style>')[0]
const tools=base.slice(base.indexOf('const $=id=>'),base.indexOf('const metric='))
if(!tools||!css)throw Error('A5 template changed')
const files={}
for(const k of ['annual','matched','comparisons','crosswalk','gauges','station_runs','runs','storms','qc','variation','examples','traces'])files[k]=read(k+'.csv')
function integrate(r,k){
 const d=r[k+'d'],ratio=r[k+'r'],{t,p}=r
 let lo=0,hi=ratio
 for(let i=0;i<60;i++){
  const v=(lo+hi)/2
  if(v/-Math.expm1(-v)<ratio)lo=v
  else hi=v
 }
 const s=(lo+hi)/2
 const cdf=x=>x>=1?1:x<=0?0:x<t?
 t*(Math.exp(-s*(1-x/t))-Math.exp(-s))/(1-Math.exp(-s)):
 t+(1-t)*(1-Math.exp(-s*(x-t)/(1-t)))/(1-Math.exp(-s))
 const rain=Array.from({length:Math.ceil(12*d)},(_,i)=>p*(cdf((i+1)/(12*d))-cdf(i/(12*d))))
 const sum=a=>a.reduce((x,y)=>x+y,0)
 const energies=rain.map(x=>.29*x*(1-.72*Math.exp(-.6*x)))
 const windows=rain.length<6?[p]:rain.slice(5).map((_,j)=>sum(rain.slice(j,j+6)))
 const max=Math.max(...windows)
 for(const x of [sum(rain)-p,2*max-r[k+'i'],sum(energies)-r[k+'e'],ratio*p/d-r[k+'p']])if(!(Math.abs(x)<1e-8))throw Error('profile mismatch')
 return {rates:rain.map(x=>+(x*12).toFixed(7)),start:windows.indexOf(max)}
}
const [header,...rows]=files.examples.trim().split('\n')
const bins=rows.map(row=>{
 const v=row.split(','),r=Object.fromEntries(header.split(',').map((k,j)=>[k,Number(v[j])]))
 return {l:integrate(r,'l'),b:integrate(r,'b')}
})
if(bins.length!==288)throw Error('examples')
const data=JSON.stringify({files,bins}).replaceAll('<','\\u003c')
process.stdout.write(read(__dirname+'/template.html').replace('/*BASE*/',()=>css).replace('/*TOOLS*/',()=>tools).replace('/*DATA*/',()=>data))
