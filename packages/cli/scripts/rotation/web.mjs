// 모바일과 같은 앱의 경계값을 독립된 Chrome 세션에서 확인한다.
import assert from 'node:assert/strict';
import {execFile,execFileSync} from 'node:child_process';
import {randomUUID} from 'node:crypto';
import {once} from 'node:events';
import {cpSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {promisify} from 'node:util';
import {digest} from '../../src/graph-files.mjs';

const [dir,bundler]=process.argv.slice(2);
assert.ok(dir&&['vite','rspack'].includes(bundler));
const root=resolve(dir),project=join(root,'app'),out=join(root,'web');
mkdirSync(root,{mode:0o700});
cpSync(new URL('./app/',import.meta.url),project,{recursive:true});
const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
const result=JSON.parse(execFileSync(process.execPath,[cli,'build','--project',project,'--platform','web',
  '--bundler',bundler,'--out',out,'--json'],{encoding:'utf8'})).data;
const load=file=>readFileSync(join(out,file));
assert.equal(result.bundler,bundler);
for(const file of result.files) assert.equal(digest(load(file.name)),file.sha256);
const server=createServer((req,res)=>{
  if(req.url==='/') res.writeHead(200,{'Content-Type':'text/html'}).end(load('index.html'));
  else if(req.url==='/app.js') res.writeHead(200,{'Content-Type':'text/javascript'}).end(load('app.js'));
  else res.writeHead(404).end();
});
const session='rotation-'+randomUUID();
const {HOME,USER,TMPDIR,PATH}=process.env;
const agent=async(...args)=>(await promisify(execFile)(process.env.AGENT_BROWSER_BIN||'agent-browser',
  ['--session',session,...args],{env:{HOME,USER,TMPDIR,PATH},timeout:30000,encoding:'utf8'})).stdout;
const steps=[];
try {
  server.listen(0,'127.0.0.1');
  await once(server,'listening');
  await agent('open','http://127.0.0.1:'+server.address().port+'/');
  for(const width of [599,600,599]) {
    await agent('set','viewport',String(width),'420');
    await agent('click','button');
    const count=steps.length+1;
    const expected='입력 '+[count,count,count].join(' ');
    await agent('wait','--text',expected);
    const step=JSON.parse(await agent('eval',"(()=>{const b=document.querySelector('button');return {browser:navigator.userAgent,scale:devicePixelRatio,locale:navigator.language,viewport:[innerWidth,innerHeight],labels:[...document.querySelectorAll('p')].map(p=>p.textContent),bounds:b.getBoundingClientRect().toJSON(),color:getComputedStyle(b).backgroundColor,media:matchMedia('(min-width: 600px)').matches}})()"));
    steps.push(step);
    writeFileSync(join(root,'result.json'),JSON.stringify({bundler,files:result.files,steps},null,2)+'\n');
    await agent('screenshot',join(root,'step-'+count+'.png'));
    assert.deepEqual(step.viewport,[width,420]);
    assert.equal(step.media,width>=600);
    assert.equal(step.labels[1],steps[0].labels[1]);
    assert.ok(step.labels.includes(expected));
    assert.equal(step.color,width>=600?'rgb(5, 122, 66)':'rgb(36, 79, 202)');
    const {x,y,width:w,height:h}=step.bounds;
    for(const [value,target] of [[x,24],[y,204],[w,width-48],[h,width>=600?56:48]]) {
      assert.ok(Math.abs(value-target)<0.01,value+' / '+target);
    }
    console.log(bundler,width,w,h,step.color,expected);
  }
} finally {
  server.close();
  server.closeAllConnections();
  await agent('close');
}
