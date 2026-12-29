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

const [dir,android,ios,socket,bundler='vite',inset='28',profile='plain',owner='cli',scope]=process.argv.slice(2);
assert.ok(scope===undefined || scope==='--web-only');
assert.ok(['28','44'].includes(inset));
const padding=Number(inset);
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
assert.ok(['cli','plugin'].includes(owner));
const output=resolve(dir);
mkdirSync(output,{mode:0o700});
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const project=join(output,'project');
const run=(...args)=>JSON.parse(execFileSync(process.execPath,[cli,...args,'--json'],
  {stdio:['ignore','pipe','inherit'],encoding:'utf8'})).data;
run('create',project,'--renderer','document');
assert.ok(['plain','font','control','imports','nested-font','root-font'].includes(profile));
const nested=profile==='nested-font';
const combined=nested||profile==='root-font';
const font=profile==='font'||combined;
const imported=profile==='imports'||combined;
const sample=profile==='control'||font;
const urlFont='spinon:///fonts/4168656d.ttf';
const face='@font-face { font-family: "Ahem"; src: url("./face.ttf") format("truetype"); }';
const bytes=readFileSync(join(root,'tests/fixtures/resources/c15/Ahem.ttf'));
if (font) writeFileSync(join(project,'face.ttf'),bytes);
const sheet=readFileSync(join(root,'packages/cli/examples/record/App.css'),'utf8').replace('padding: 28px','padding: '+padding+'px');
const children={
  'base.css':'.page { padding: 7px; }\n',
  'theme.css':'@import "./spacing.css";\n.title { font-size: 21px; }\n',
  'spacing.css':'.page { padding: '+padding+'px; }\n',
};
if (nested) children['theme.css']+=face;
if (imported) for (const [name,text] of Object.entries(children)) writeFileSync(join(project,name),text);
const source=imported?'@import "./base.css";\n@import "./theme.css";\n'+sheet.replace('.page { padding: '+padding+'px; }',''):sheet+(sample?'\n.sample { color: #da1066; font-family: "Ahem"; font-size: 20px; line-height: 40px; }\n':'')+(font?face:'');
const input=combined?source+'\n.sample { color: #da1066; font-family: "Ahem"; font-size: 20px; line-height: 40px; }\n'+(nested?'':face):source;
writeFileSync(join(project,'App.css'),input);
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
    <p>{label}</p>${sample ? '<p className="sample">{label === "초기 0" ? "XXXX" : "XXXXXX"}</p>' : ''}
    <button onClick={load}>열기</button>
  </div>
}`);
async function independent(platform,out) {
  const {spinonVite,spinonRspack}=await import('../plugins.mjs');
  const create=bundler==='vite'?spinonVite:spinonRspack;
  const target=platform==='web'?{}:{applicationId:'dev.spinon.notes',runtimeId:'runtime:0.1.0',native:true};
  const {config,write}=await create({project,platform,...target});
  if (bundler==='vite') return write(await (await import('vite')).build(config),out);
  const {rspack}=await import('@rspack/core');
  const compiler=rspack(config);
  try {
    const stats=await new Promise((resolve,reject)=>compiler.run((e,s)=>e?reject(e):resolve(s)));
    return await write(stats,out);
  } finally {
    await new Promise((resolve,reject)=>compiler.close(e=>e?reject(e):resolve()));
  }
}

for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  if (scope==='--web-only' && platform!=='web') continue;
  const out=join(output,platform);
  const web=platform==='web';
  const build=owner==='plugin'?await independent(platform,out):run(...(web?['build','--chunks']:['graph','--embed','--app-id','dev.spinon.notes','--runtime-id','runtime:0.1.0']),
    '--bundler',bundler,'--platform',platform,'--project',project,'--out',out);
  const load=name=>readFileSync(join(out,name));
  const css=web?input:input.replace(face,'/* '+urlFont+' */');
  let check={...(owner==='plugin'?{owner}:{}),bundler,platform,padding,css:{sha256:digest(css),bytes:Buffer.byteLength(css)}};
  assert.equal(build.analysis,'analysis.json');
  writeFileSync(join(output,platform+'-analysis.json'),load(build.analysis));
  const expected=imported?{'app.css':css,...children}:{'app.css':css};
  if (nested && !web) expected['theme.css']=expected['theme.css'].replace(face,'/* '+urlFont+' */');
  if (imported) {
    check.styleHashes=Object.fromEntries(Object.entries(expected).map(([name,text])=>[name,digest(text)]));
    if (web) {
      assert.ok(load('index.html').includes('href="./app.css"'));
      for (const [name,text] of Object.entries(expected)) assert.equal(load(name).toString(),text);
    }
  }
  if (web && !font && !imported) assert.ok(load('index.html').includes('<style>'+css+'</style>'));
  if (web && font) {
    assert.ok(load('index.html').includes('href="./app.css"'));
    assert.deepEqual(load('face.ttf'),bytes);
    assert.equal(load('app.css').toString(),css);
  }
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
    const imports={'app.css':['base.css','theme.css'],'theme.css':['spacing.css']};
    assert.deepEqual(manifest.resources.filter(r=>r.kind==='stylesheet'),Object.entries(expected).map(([id,text])=>{
      const references=imported && imports[id]?imports[id].map(resourceId=>({kind:'stylesheet-import',resourceId})):[];
      if (font && id===(nested?'theme.css':'app.css')) references.push({kind:'asset-url',resourceId:urlFont});
      assert.deepEqual(files.get('sha256:'+digest(text)),Buffer.from(text));
      return {id,kind:'stylesheet',mediaType:'text/css',objectId:'sha256:'+digest(text),...(references.length?{references}:{})};
    }));
    if (font) {
      assert.deepEqual(manifest.resources.filter(r=>r.kind==='font'),
        [{id:urlFont,kind:'font',mediaType:'font/ttf',objectId:'sha256:'+digest(bytes)}]);
      assert.deepEqual(files.get('sha256:'+digest(bytes)),bytes);
    }
    assert.deepEqual(files.get('sha256:'+digest(css)),Buffer.from(css));
    assert.deepEqual(JSON.parse(load('analysis.json')).totals.stylesheet,{count:Object.keys(expected).length,bytes:Object.values(expected).reduce((n,s)=>n+Buffer.byteLength(s),0)});
    let refs=0;
    for (const chunk of manifest.chunks) {
      const code=files.get(manifest.resources.find(r=>r.id===chunk.javascriptResourceId).objectId).toString();
      assert.ok(!code.includes(png.toString('base64')));
      const assets=code.includes(url)?[url]:[];
      refs+=assets.length;
      if (chunk.kind==='entry') assets.unshift('app.css');
      assert.deepEqual(chunk.resourceIds,assets);
    }
    assert.ok(refs);
    check.image={url,sha256:digest(png),bytes:png.length,refs};
    const binary=platform==='ios'?load('Spinon.app/Spinon'):execFileSync('unzip',
      ['-p',join(out,'Spinon.apk'),'lib/arm64-v8a/libcounter.so'],{maxBuffer:192*1024*1024});
    assert.ok(binary.includes(Buffer.from(payload)) && binary.includes(Buffer.from(target)));
    assert.ok(binary.includes('<style></style></head><body><main id="app"></main>'));
    assert.ok(!binary.includes(css));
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
      const mime=req.url.endsWith('.css')?'text/css':req.url==='/face.ttf'?'font/ttf':'text/javascript';
      res.writeHead(200,{'Content-Type':mime,'Access-Control-Allow-Origin':'*'}).end(load(req.url.slice(1)));
    });
    server.listen(0,'127.0.0.1');
    await once(server,'listening');
    check.chunks=build.chunks;
    check.fetched=fetched;
  }
  const host=web ? await browser(name=>name==='index.html' ?
    load(name).toString().replace('src="./app.js"','src="http://127.0.0.1:'+server.address().port+'/app.js"')
      .replace('href="./app.css"','href="http://127.0.0.1:'+server.address().port+'/app.css"') :
    load(name)) : mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  try {
    const device=await host.start();
    const scale=platform==='android' ? Number([...host.android('wm','density').matchAll(/density: (\d+)/g)].at(-1)[1])/160 : 1;
    check.scale=scale;
    async function capture(stage,expected) {
      let rows,button;
      for (let i=0;i<24;i++) {
        await sleep(250);
        rows=host.observe();
        button=rows.find(r=>r.label==='열기' && (r.tag==='button'||r.role?.endsWith('Button')));
        if (button && rows.some(r=>r.label===expected)) break;
      }
      if (sample) assert.ok(rows.some(row=>row.label===(stage==='initial'?'XXXX':'XXXXXX')));
      if (web && imported) for (const path of Object.keys(check.styleHashes)) assert.ok(fetched.includes('/'+path));
      if (web && font) assert.ok(fetched.includes('/face.ttf'));
      if (web && combined) {
        check.typeface=host.evaluate(`(()=>{
          const text=document.querySelector('.sample');
          const range=document.createRange();
          range.selectNodeContents(text);
          return {loaded:[...document.fonts].some(f=>f.family==='Ahem'&&f.status==='loaded'),
            width:range.getBoundingClientRect().width,family:getComputedStyle(text).fontFamily};
        })()`);
        assert.deepEqual(check.typeface,{loaded:true,width:stage==='initial'?80:120,family:'Ahem'});
      }
      const png=join(output,platform+'-'+stage+'.png');
      host.capture(png);
      const proof=combined?{png:digest(readFileSync(png))}:{};
      writeFileSync(join(output,platform+'-'+stage+'.json'),JSON.stringify({...check,rows,...proof},null,2)+'\n');
      assert.ok(button?.enabled && rows.some(r=>r.label===expected),platform+' '+stage);
      const {x,width,height}=button.frame;
      for (const [value,want] of [[x,padding],[width,264],[height,52]]) {
        assert.ok(Math.abs(value/scale-want)<=1,platform+' '+stage+' '+value+'/'+scale+' expected '+want);
      }
      console.log(platform,stage,expected,check.chunks || 1,'x',x,'scale',scale);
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
