// Hanya untuk PostgreSQL 16 lokal di Windows. Tidak membaca koneksi eksternal.
import { randomBytes } from 'node:crypto'
import { existsSync, readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import pg from '../.local/node_modules/pg/lib/index.js'
process.chdir(fileURLToPath(new URL('..',import.meta.url)))
const bin = resolve('.local/node_modules/@embedded-postgres/windows-x64/native/bin')
const data = resolve('.local/pgdata'), port = 55432
const run=(exe,args)=>execFileSync(resolve(bin,exe+'.exe'), args, {stdio:'inherit',windowsHide:true})
const random=()=>randomBytes(32).toString('hex')
if (process.argv[2]==='stop') {
  run('pg_ctl',['stop','-D',data,'-m','fast'])
  process.exit()
}
if (!existsSync('.local/dbpass')) writeFileSync('.local/dbpass',random(),{flag:'wx',mode:0o600})
const password=readFileSync('.local/dbpass','utf8').trim()
if(!existsSync(data+'/PG_VERSION')) run('initdb',['-D',data,'-U','rd_owner','--encoding=UTF8','--locale=C','--auth=scram-sha-256','--pwfile='+resolve('.local/dbpass')])
const connect=()=>new pg.Client({user:'rd_owner',password,host:'127.0.0.1',port,database:'postgres',connectionTimeoutMillis:5000})
let client=connect()
try {
  await client.connect()
} catch (error) {
  if (error.code!=='ECONNREFUSED') throw error
  run('pg_ctl',['start','-D',data,'-l',resolve('.local/postgres.log'),'-o','-h 127.0.0.1 -p '+port,'-w'])
  client=connect()
  await client.connect()
}
if(!existsSync('.local/appkey')) writeFileSync('.local/appkey',random(),{flag:'wx',mode:0o600})
const appkey=readFileSync('.local/appkey','utf8').trim()
if(!/^[a-f0-9]{64}$/.test(appkey)) throw Error('Kunci lokal rusak')
if(!(await client.query("SELECT 1 FROM pg_roles WHERE rolname='rd_app'")).rowCount) await client.query("CREATE ROLE rd_app LOGIN PASSWORD '"+appkey+"'")
for(const db of ['rd_local','rd_test','rd_e2e']){
  if(!(await client.query('SELECT 1 FROM pg_database WHERE datname=$1',[db])).rowCount) await client.query('CREATE DATABASE '+db)
  const env='backend/.env'+(db==='rd_local'?'':'.'+db.slice(3))
  const suffix='@127.0.0.1:'+port+'/'+db
  const dir='../.local/mail-'+db
  mkdirSync(resolve('backend',dir),{recursive:true})
  if(!existsSync(env))writeFileSync(env,[
    'DATABASE_URL=postgres://rd_app:'+appkey+suffix,
    'MIGRATION_URL=postgres://rd_owner:'+password+suffix,
    'DATA_KEY='+random(),'MAIL_DIR='+dir,'APP_ORIGIN=http://localhost:5173',
    'APP_ENV='+db.slice(3),''
  ].join('\n'),{flag:'wx',mode:0o600})
}
console.log('PostgreSQL siap di loopback', (await client.query('show server_version')).rows[0].server_version)
await client.end()
