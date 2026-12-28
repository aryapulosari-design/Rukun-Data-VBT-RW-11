import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const schema=JSON.parse(readFileSync('api/openapi.json','utf8'))
const code=readFileSync('backend/src/controllers/akses.rs','utf8')
const ids=new Set()
for(const [path,ops] of Object.entries(schema.paths)){
 for(const op of Object.values(ops)){
 assert(!ids.has(op.operationId));ids.add(op.operationId)
 if(op['x-local'])assert(code.includes('"'+path+'"'),path)
 }
}
for(const [,name] of JSON.stringify(schema).matchAll(/"#\/components\/schemas\/([^"]+)"/g))assert(schema.components.schemas[name],name)
const srs=readFileSync('docs/02_SRS.md','utf8')
const matrix=readFileSync('docs/15_Matriks_Uji.md','utf8')
for(let i=1;i<=42;i++){
 const n=String(i).padStart(2,'0')
 assert(srs.includes('| FR-'+n+' |')&&matrix.includes('| AT-'+n+' | FR-'+n+' |'))
}
console.log(ids.size+' operasi unik, referensi lengkap, 42 pasangan FR/AT')
