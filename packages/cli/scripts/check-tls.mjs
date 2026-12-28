import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {once} from 'node:events';
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:https';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {browser,mobile} from './record-host.mjs';
import {adb,root,simctl} from '../src/common.mjs';
import {digest} from '../src/graph-files.mjs';

const [dir,android,ios,socket,bundler='vite',mode='both']=process.argv.slice(2);
assert.ok(['vite','rspack'].includes(bundler) && ['both','registry','local'].includes(mode));
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET);
const output=resolve(dir);
mkdirSync(output,{mode:0o700});
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const expected=readFileSync(join(root,'bun.lock'),'utf8').match(/"react": \["react@19\.2\.8", "", \{\}, "(sha512-[A-Za-z0-9+/]+=*)"/)?.[1];
assert.ok(expected);
const reverse=(...args)=>execFileSync(adb,['-s',android,'reverse',...args],{encoding:'utf8'});
const registry='https://registry.npmjs.org/react/19.2.8';

function untrusted() {
  const dir=mkdtempSync(join(output,'temporary-'));
  const cert=join(dir,'server.crt'),key=join(dir,'key.pem');
  try {
    execFileSync('openssl',['req','-x509','-newkey','rsa:2048','-nodes','-days','1','-subj','/CN=127.0.0.1',
      '-addext','subjectAltName=IP:127.0.0.1','-out',cert,'-keyout',key],{stdio:'pipe'});
    return {cert:readFileSync(cert),key:readFileSync(key)};
  } finally {rmSync(dir,{recursive:true,force:true});}
}

async function verify(platform,id,local) {
  const web=platform==='web',apple=platform==='ios';
  const name=platform+(local?'-local':'-registry');
  const out=join(output,name);
  const app=join(output,name+'-app');
  mkdirSync(app);
  const events={connections:0,tlsErrors:[],authorizedSessions:0,requests:0};
  let server,forwarded,host;
  try {
    let url=registry;
    if (local) {
      server=createServer(untrusted(),(req,res)=>{events.requests++;res.end('unexpected');});
      server.on('connection',()=>events.connections++);
      server.on('secureConnection',()=>events.authorizedSessions++);
      server.on('tlsClientError',error=>events.tlsErrors.push(error.code??error.name));
      server.listen(0,'127.0.0.1');
      await once(server,'listening');
      const {port}=server.address();
      url='https://127.0.0.1:'+port+'/check';
      if (platform==='android') {
        const spec='tcp:'+port;
        reverse('--no-rebind',spec,spec);
        forwarded=spec;
      }
    }
    writeFileSync(join(app,'spinon.json'),JSON.stringify({schemaVersion:1,renderer:'document',
      entry:'App.jsx',networkOrigin:new URL(url).origin}));
    copyFileSync(new URL('./tls-input.jsx',import.meta.url),join(app,'App.jsx'));
    copyFileSync(join(root,'packages/cli/examples/record/App.css'),join(app,'App.css'));
    writeFileSync(join(app,'target.js'),'export const url='+JSON.stringify(url)+',integrity='+JSON.stringify(local?'':expected)+';');
    const build=JSON.parse(execFileSync(process.execPath,[cli,'build','--project',app,'--out',out,
      '--bundler',bundler,'--platform',platform,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']})).data;
    const load=file=>readFileSync(join(out,file));
    for (const file of build.files) assert.equal(digest(load(file.name)),file.sha256);
    if (apple) assert.ok(!execFileSync('xcrun',[...simctl,'listapps',ios],{encoding:'utf8'}).includes('dev.spinon.preview.'));
    host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
    const device=await host.start();
    async function capture(initial) {
      const stage=name+(initial?'-initial':'-result');
      let rows,button;
      for(let i=0;i<22;i++) {
        await sleep(initial?320:800);
        rows=host.observe('HTTPS 검사');
        button=rows.find(r=>r.label==='확인' && (r.tag==='button'||r.role?.endsWith('Button')));
        if (button && rows.some(r=>initial?r.label==='대기':/^(TypeError|오류 |HTTP |200 |응답 |인증 )/.test(r.label))) break;
      }
      await sleep(150);
      const file=join(output,stage+'.png');
      host.capture(file);
      const data={bundler,platform,device,url,files:build.files,...(local?{events}:{integrity:expected}),rows,png:digest(readFileSync(file))};
      writeFileSync(join(output,stage+'.json'),JSON.stringify(data,null,2)+'\n');
      console.log(platform,stage,rows.map(row=>row.label).filter(Boolean).join('|'));
      assert.ok(rows.some(row=>row.label==='HTTPS 검사') && button?.enabled===initial);
      const want=initial?'대기':local?'TypeError':'200 react 19.2.8 일치';
      assert.ok(rows.some(row=>row.label===want),stage+' '+want);
      return button.frame;
    }
    const {x,y,width,height}=await capture(true);
    assert.equal(events.connections,0);
    host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    await capture(false);
    if (local) {
      assert.equal(events.requests,0);
      assert.equal(events.authorizedSessions,0);
      if (!web) assert.ok(events.connections>0 && events.tlsErrors.length>0);
    }
  } finally {
    try { host?.close(); }
    finally {
      server?.close();server?.closeAllConnections();
      if (forwarded) reverse('--remove',forwarded);
    }
  }
}

for(const local of [false,true]) {
  if (mode!=='both' && local!==(mode==='local')) continue;
  for (const [platform,id] of [['web'],['android',android],['ios',ios]]) await verify(platform,id,local);
}
