// Standalone data transport. Read the published Open-Meteo files through
// the installed OM reader CLI dependency. No model calculations here.
import {OmFileReader, OmHttpBackend, OmDataType} from '@openmeteo/file-reader'
import fs from 'node:fs'
const [axis,chunk] = process.argv.slice(2)
const width = chunk.startsWith('chunk_') ? 504 : Number(chunk.slice(5)) % 4 === 0 ? 8784 : 8760
const pts = fs.readFileSync(process.argv[4]||'cells','utf8').trim().split('\n')
const url = 'https://openmeteo.s3.amazonaws.com/data/copernicus_era5/'+axis+'/'+chunk+'.om'
const dir=axis+'_'+chunk
fs.mkdirSync(dir,{recursive:true})
const r=await OmFileReader.create(new OmHttpBackend({url}))
if(String(r.getDimensions())!=='721,1440,'+width) throw Error(url)
for(let i=0;i<pts.length;i+=10){
 await Promise.all(pts.slice(i,i+10).map(async key=>{
  const file=dir+'/'+key.replace(' ','_')
  if(fs.existsSync(file)&&fs.statSync(file).size===4*width)return
  const [y,x]=key.split(' ').map(Number)
  for(let attempt=0;;attempt++){
   try {
    const a=await r.read({type:OmDataType.FloatArray,ranges:[{start:y,end:y+1},{start:x,end:x+1},{start:0,end:width}]})
    if(a.length!==width||!a.every(Number.isFinite))throw Error(file)
    fs.writeFileSync(file+'.tmp',Buffer.from(a.buffer,a.byteOffset,a.byteLength))
    fs.renameSync(file+'.tmp',file)
    return
   }catch(err){if(attempt>=4)throw err; await new Promise(done=>setTimeout(done,2000*(attempt+1)))}
  }
 }))
}
console.log(url,pts.length)
process.exit(0)
