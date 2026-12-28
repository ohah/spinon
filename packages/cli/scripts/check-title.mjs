import assert from 'node:assert/strict';
import { execFile,execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { mkdirSync,readFileSync,writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { join,resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

const [directory,bundler='vite']=process.argv.slice(2);
assert.ok(directory && ['vite','rspack'].includes(bundler));
const root=resolve(directory),out=join(root,'app');
mkdirSync(root,{mode:0o700});
const local=name=>fileURLToPath(new URL(name,import.meta.url));
const build=JSON.parse(execFileSync(process.execPath,[local('../src/main.mjs'),'build','--platform','web',
  '--project',local('../examples/history'),'--bundler',bundler,'--out',out,'--json'])).data;
const server=createServer((req,res)=>{
  if(req.url==='/') res.writeHead(200,{'Content-Type':'text/html'}).end(readFileSync(join(out,'index.html')));
  else if(req.url==='/app.js') res.writeHead(200,{'Content-Type':'text/javascript'}).end(readFileSync(join(out,'app.js')));
  else res.writeHead(404).end();
});
const {PATH,USER,HOME,TMPDIR}=process.env;
const session='spinon-title-'+randomUUID();
const agent=async(...args)=>(await promisify(execFile)('agent-browser',['--session',session,...args],
  {timeout:20000,env:{PATH,USER,HOME,TMPDIR}})).stdout;
const results=[];
async function frame(name,title,url) {
  const code='({title:document.title,heading:document.querySelector("#spinon-screen-title")?.textContent,path:location.pathname+location.search+location.hash,state:history.state})';
  let info;
  for(let i=0;i<20;i++){
    info=JSON.parse(await agent('eval',code));
    if(info.title===title && info.path===url) break;
    await sleep(100);
  }
  const tree=await agent('snapshot');
  results.push({name,...info,tree});
  writeFileSync(join(root,'result.json'),JSON.stringify({bundler,files:build.files,results},null,2)+'\n');
  await agent('screenshot',join(root,name+'.png'));
  assert.equal(info.path,url);
  assert.equal(info.title,title);
  assert.equal(info.heading,title);
  const headings=tree.split('\n').filter(line=>line.includes('- heading '));
  assert.equal(headings.length,1);
  assert.ok(headings[0].includes('"'+title+'"') && headings[0].includes('level=1'),headings[0]);
  console.log(name,info.title,info.path);
}
try {
  server.listen(0,'127.0.0.1');
  await once(server,'listening');
  await agent('open','http://127.0.0.1:'+server.address().port+'/');
  await frame('initial','처음 목록','/feed?q=1&q=2#list');
  await agent('find','role','button','click','--name','상세 열기');
  await frame('pushed','상세 42','/feed/42?tab=comments');
  await agent('find','role','button','click','--name','상세 교체');
  await frame('replaced','상세 43','/feed/43?tab=next');
  await agent('back');
  await frame('returned','처음 목록','/feed?q=1&q=2#list');
  assert.deepEqual(results.at(-1).state,results[0].state);
} finally {server.close();await agent('close');}
