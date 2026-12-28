import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { once } from 'node:events';
import { execFileSync } from 'node:child_process';
import { mkdirSync,readFileSync,writeFileSync,copyFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { browser,mobile } from './record-host.mjs';
import { root,simctl } from '../src/common.mjs';
import { digest } from '../src/graph-files.mjs';
import { embeddedSource } from '../src/graph.mjs';

const [dir,android,ios,socket,bundler='vite']=process.argv.slice(2);
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
const output=resolve(dir);
mkdirSync(output,{mode:0o700});
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const project=join(output,'project');
const run=(...args)=>JSON.parse(execFileSync(process.execPath,[cli,...args,'--json'],
  {stdio:['ignore','pipe','inherit'],encoding:'utf8'})).data;
run('create',project,'--renderer','document');
copyFileSync(join(root,'packages/cli/examples/record/App.css'),join(project,'App.css'));
copyFileSync(join(root,'assets/spinon-icon-192.png'),join(project,'icon.png'));
writeFileSync(join(project,'record.js'),`globalThis.recordLoads = (globalThis.recordLoads || 0) + 1
export const name = '기록'
`);
writeFileSync(join(project,'App.jsx'),`import {useState} from 'react'
import icon from './icon.png'
export default function App() {
  const [label,setLabel] = useState('초기 ' + (globalThis.recordLoads || 0))
  async function load() {
    const a = await import('./record.js')
    const b = await import('./record.js')
    setLabel(a === b ? a.name + ' ' + globalThis.recordLoads : '중복')
  }
  return <div className="page">
    <div className="brand"><img alt="스피논" src={icon} /><p className="title">출석 기록</p></div>
    <p>{label}</p>
    <button onClick={load}>열기</button>
  </div>
}`);
for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  const out=join(output,platform);
  const web=platform==='web';
  const build=run(...(web?['build','--chunks']:['graph','--embed','--app-id','dev.spinon.notes','--runtime-id','runtime:0.1.0']),
    '--bundler',bundler,'--platform',platform,'--project',project,'--out',out);
  const load=name=>readFileSync(join(out,name));
  let check={bundler,platform};
  if (!web) {
    const manifest=JSON.parse(load('manifest.json'));
    const files=new Map(manifest.objects.map(({id})=>[id,load('objects/'+id.slice(7))]));
    const {payload,target}=embeddedSource({manifest,files});
    const png=readFileSync(join(project,'icon.png'));
    const images=manifest.resources.filter(r=>r.kind==='image');
    const url='spinon:///images/'+digest('icon.png')+'.png';
    assert.deepEqual(images,[{id:url,kind:'image',mediaType:'image/png',objectId:'sha256:'+digest(png)}]);
    assert.deepEqual(files.get(images[0].objectId),png);
    assert.deepEqual(JSON.parse(load('analysis.json')).totals.image,{count:1,bytes:png.length});
    let refs=0;
    for (const chunk of manifest.chunks) {
      const code=files.get(manifest.resources.find(r=>r.id===chunk.javascriptResourceId).objectId).toString();
      assert.ok(!code.includes(png.toString('base64')));
      assert.deepEqual(chunk.resourceIds,code.includes(url)?[url]:[]);
      refs+=chunk.resourceIds.length;
    }
    assert.ok(refs);
    check.image={url,sha256:digest(png),bytes:png.length,refs};
    const binary=platform==='ios'?load('Spinon.app/Spinon'):execFileSync('unzip',
      ['-p',join(out,'Spinon.apk'),'lib/arm64-v8a/libcounter.so'],{maxBuffer:192*1024*1024});
    assert.ok(binary.includes(Buffer.from(payload)) && binary.includes(Buffer.from(target)));
    assert.ok(build.embedded && manifest.chunks.length>1 && manifest.chunks.some(c=>c.dependencies.some(d=>d.kind==='dynamic')));
    check={...check,manifest:digest(load('manifest.json')),payload:digest(payload),binary:digest(binary),chunks:manifest.chunks.length};
    writeFileSync(join(output,platform+'-manifest.json'),load('manifest.json'));
  }
  let server;
  const fetched=[];
  if (web) {
    const names=new Set(build.files.map(f=>'/'+f.name));
    server=createServer((req,res)=>{
      if (!names.has(req.url)) return res.writeHead(404).end();
      fetched.push(req.url);
      res.writeHead(200,{'Content-Type':'text/javascript','Access-Control-Allow-Origin':'*'}).end(load(req.url.slice(1)));
    });
    server.listen(0,'127.0.0.1');
    await once(server,'listening');
    check.chunks=build.chunks;
    check.fetched=fetched;
  }
  const host=web ? await browser(name=>name==='index.html' ?
    load(name).toString().replace('src="./app.js"','src="http://127.0.0.1:'+server.address().port+'/app.js"') :
    load(name)) : mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  try {
    const device=await host.start();
    async function capture(stage,expected) {
      let rows,button;
      for (let i=0;i<10;i++) {
        await sleep(250);
        rows=host.observe();
        button=rows.find(r=>r.label==='열기' && (r.tag==='button'||r.role?.endsWith('Button')));
        if (button && rows.some(r=>r.label===expected)) break;
      }
      writeFileSync(join(output,platform+'-'+stage+'.json'),JSON.stringify({...check,rows},null,2)+'\n');
      host.capture(join(output,platform+'-'+stage+'.png'));
      assert.ok(button?.enabled && rows.some(r=>r.label===expected),platform+' '+stage);
      console.log(platform,stage,expected,check.chunks || 1);
      return button;
    }
    const first=await capture('initial','초기 0');
    const before=fetched.length;
    const {x,y,width,height}=first.frame;
    host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    await capture('tap','기록 1');
    if (web) { assert.ok(fetched.length > before); continue; }
    if (platform==='android') host.android('input','keyevent','3');
    else {
      const {PATH,HOME,USER,TMPDIR,IDB}=process.env;
      execFileSync(IDB||'idb',['--companion',socket,'ui','button','HOME'],
        {env:{PATH,HOME,USER,TMPDIR},timeout:15000,stdio:'pipe'});
    }
    await sleep(1400);
    if (platform==='android') host.android('am','start','-n',device.app+'/dev.spinon.counter.SpinonActivity');
    else execFileSync('xcrun',[...simctl,'launch',ios,device.app]);
    await sleep(850);
    await capture('resumed','기록 1');
  } finally {host.close();server?.close();server?.closeAllConnections();}
}
