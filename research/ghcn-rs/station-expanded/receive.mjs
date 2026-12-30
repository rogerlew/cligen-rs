// Same OM reader and exact station cells as station-reconstruction/receive.mjs.
// Bound outstanding reads without making the entire group wait for its slowest cell.
import {OmFileReader, OmHttpBackend, OmDataType} from '@openmeteo/file-reader'
import fs from 'node:fs'
const [axis, chunk, list] = process.argv.slice(2)
const width = chunk.startsWith('chunk_') ? 504 : Number(chunk.slice(5)) % 4 === 0 ? 8784 : 8760
const dir = axis + '_' + chunk
const keys = fs.readFileSync(list,'utf8').trim().split('\n').filter(Boolean)
const todo = keys.filter(key => {
  const file = dir+'/'+key.replace(' ','_')
  return !fs.existsSync(file) || fs.statSync(file).size !== 4*width
})
if (!todo.length) process.exit(0)
fs.mkdirSync(dir,{recursive:true})
const url = 'https://openmeteo.s3.amazonaws.com/data/copernicus_era5/'+axis+'/'+chunk+'.om'
const reader = await OmFileReader.create(new OmHttpBackend({url}))
if (String(reader.getDimensions()) !== '721,1440,'+width) throw Error(url)
async function fetchCell(key) {
  const [y,x] = key.split(' ').map(Number)
  const file = dir+'/'+key.replace(' ','_')
  for(let attempt=0;;attempt++){
    try {
      const values = await reader.read({type:OmDataType.FloatArray,ranges:[{start:y,end:y+1},{start:x,end:x+1},{start:0,end:width}]})
      if (values.length !== width || !values.every(Number.isFinite)) throw Error(file)
      fs.writeFileSync(file+'.tmp',Buffer.from(values.buffer,values.byteOffset,values.byteLength))
      fs.renameSync(file+'.tmp',file)
      return
    } catch(err) {
      if (attempt>=4) throw err
      await new Promise(done=>setTimeout(done,2000*(attempt+1)))
    }
  }
}
let next=0
await Promise.all(Array.from({length:16},async ()=>{
  while(next<todo.length) await fetchCell(todo[next++])
}))
console.log(url,keys.length)
process.exit(0)
