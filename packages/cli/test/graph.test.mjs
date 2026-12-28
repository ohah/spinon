import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';
import { embeddedSource,snapshot } from '../src/graph.mjs';

const cli = fileURLToPath(new URL('../src/main.mjs',import.meta.url));
function run(expected,...args) {
  const result = spawnSync(process.execPath,[cli,...args,'--json'],{encoding:'utf8',timeout:30000,
    env:{...process.env,SPINON_V8_DIR:'/missing',ANDROID_SDK_ROOT:'/missing'}});
  assert.equal(result.status,expected,result.stderr || result.stdout);
  const packet = JSON.parse(result.stdout);
  assert.equal(packet.ok,expected===0);
  return packet.data || packet.error;
}
function app(t) {
  const root = mkdtempSync(join(tmpdir(),'spinon-graph-cli-'));
  t.after(()=>rmSync(root,{recursive:true,force:true}));
  const project = join(root,'한글 앱');
  run(0,'create',project);
  return {root,project,args:['graph','--project',project,'--app-id','net.example.app','--runtime-id','runtime:test']};
}
const read = file=>JSON.parse(readFileSync(file,'utf8'));

test('실제 React 빌드의 JS 원본과 각 소스맵을 보존하고 두 플랫폼용 그래프를 분리한다',t=>{
  const {root,project,args} = app(t);
  const source = "export const next = n => n + 1; // 🍀\n";
  writeFileSync(join(project,'step.js'),source);
  writeFileSync(join(project,'App.jsx'),`import {useState} from 'react';
export default function App() {
  const [value,update] = useState(0);
  return <button onClick={async () => update((await import('./step.js')).next)}>{value}</button>;
}`);
  const snapshots = new Set();
  for (const bundler of ['vite','rspack']) for (const platform of ['android','ios']) {
    const out = join(root,bundler+'-'+platform);
    const command = [...args,'--bundler',bundler,'--platform',platform,'--out',out];
    const result = run(0,...command);
    const manifest = read(join(out,'manifest.json'));
    assert.equal(result.bundler,bundler);
    assert.equal(result.applicationId,'net.example.app');
    assert.equal(manifest.applicationId,result.applicationId);
    assert.equal(manifest.runtimeId,'runtime:test');
    assert.equal(manifest.graphSchemaVersion,1);
    assert.equal(result.snapshotId,manifest.snapshotId);
    assert.deepEqual(manifest.target,{platform,architecture:platform==='ios' ? 'arm64' : 'arm64-v8a'});
    assert.deepEqual(manifest.features,[{id:'main',entryChunkId:'app.js'}]);
    snapshots.add(manifest.snapshotId);
    assert.equal(result.analysis,'analysis.json');
    const report=read(join(out,result.analysis));
    assert.equal(report.mode,'production');
    assert.equal(report.platform,platform);
    assert.equal(report.bundler,bundler);
    assert.equal(report.schemaVersion,1);
    assert.ok(report.stages.bundleMs>=0 && report.stages.writeMs>=0);
    const expected=[];
    const entry = manifest.chunks.find(c=>c.kind==='entry');
    assert.ok(entry.dependencies.some(d=>d.kind==='dynamic'));
    let found = false;
    assert.equal(manifest.chunks.length,result.chunks);
    for (const chunk of manifest.chunks) {
      const r=manifest.resources.find(r=>r.id===chunk.javascriptResourceId);
      const bytes=readFileSync(join(out,'objects',r.objectId.slice(7)));
      assert.equal('sha256:'+createHash('sha256').update(bytes).digest('hex'),r.objectId);
      assert.equal(manifest.objects.find(o=>o.id===r.objectId).sizeBytes,bytes.length);
      for (const edge of chunk.dependencies) {
        assert.ok(bytes.toString().includes(edge.specifier));
        assert.equal(edge.specifier,'./'+edge.chunkId);
        assert.ok(manifest.chunks.some(c=>c.id===edge.chunkId));
      }
      const name='maps/'+chunk.id+'.map';
      const original=readFileSync(join(out,name));
      expected.push({name:chunk.id,kind:'javascript',bytes:bytes.length,
        sha256:createHash('sha256').update(bytes).digest('hex')},
        {name,kind:'sourceMap',bytes:original.length,sha256:createHash('sha256').update(original).digest('hex')});
      const map=JSON.parse(original);
      assert.equal(map.file,chunk.id);
      if (map.sourcesContent.includes(source)) found=true;
    }
    assert.ok(found);
    const compare=(a,b)=>a.name.localeCompare(b.name);
    assert.deepEqual(report.files.toSorted(compare),expected.toSorted(compare));
    assert.equal(report.bytes,expected.reduce((n,f)=>n+f.bytes,0));
    for (const kind of ['javascript','sourceMap','html','stylesheet','font','image']) {
      const subset=expected.filter(f=>f.kind===kind);
      assert.deepEqual(report.totals[kind],{count:subset.length,bytes:subset.reduce((n,f)=>n+f.bytes,0)});
    }
    assert.ok(!JSON.stringify(manifest).includes('analysis.json'));
    run(3,...command);
    assert.deepEqual(read(join(out,'manifest.json')),manifest);
    assert.deepEqual(read(join(out,result.analysis)),report);
  }
  assert.equal(snapshots.size,4);
});

test('명시한 대상과 런타임을 요구하고 원본의 동적 지정자와 import 속성을 거부한다',t=>{
  const {root,project,args} = app(t);
  const out = join(root,'out');
  run(2,...args,'--platform','web','--out',out);
  run(2,'graph','--platform','ios','--project',project,'--out',out);
  run(2,...args.slice(0,-1),' bad ','--platform','ios','--out',out);
  for (const bundler of ['vite','rspack']) {
    for (const code of ["import(globalThis.path)", "import('./data.json',{with:{type:'json'}})"]) {
      writeFileSync(join(project,'App.jsx'),'export default function App() { '+code+'; return <button>0</button>; }');
      const error=run(6,...args,'--bundler',bundler,'--platform','ios','--out',out);
      assert.equal(error.details.file,'App.jsx');
      assert.equal(error.details.line,1);
      assert.equal(existsSync(out),false);
    }
  }
});

function files(parts) {
  return Object.fromEntries(Object.entries(parts).flatMap(([name,code])=>[
    [name,code],[name+'.map',JSON.stringify({version:3,file:name,sources:[],mappings:''})],
  ]));
}
test('순환 참조·재내보내기와 같은 대상의 정적·동적 참조를 구별한다',()=>{
  const graph = snapshot(files({'app.js':"export * from './a.js'; import('./a.js'); import('./a.js');",
    'a.js':"import './app.js'; export const a=1;"}),'ios','app','runtime');
  const entry = graph.manifest.chunks.find(c=>c.kind==='entry');
  assert.deepEqual(entry.dependencies.map(d=>[d.kind,d.chunkId]),[['static','a.js'],['dynamic','a.js']]);
});
test('외부 모듈·누락·속성·최상위 await·불필요한 출력은 저장 전에 거부한다',()=>{
  const cases = ["import 'fs'","import('https://example.test/x.js')","import('./missing.js')",
    "import('./app.js', {with:{type:'json'}})","import(name)",'await 0;','for await (const k of []) {}'];
  for (const input of [
    ...cases.map(code=>files({'app.js':code})),
    files({'app.js':'export {}','dead.js':'export {}'}),
    {...files({'app.js':'export {}'}),'output.css':'a{}'},
    {'app.js':'export {}'},
    {'app.js':'export {}','app.js.map':'null'},
    {'app.js':'export {}','app.js.map':JSON.stringify({version:3,file:'wrong.js',sources:[],mappings:''})},
  ]) assert.throws(()=>snapshot(input,'ios','app','runtime'),{code:'BUILD'});
});

test('create로 만든 기본 프로젝트도 graph로 출력하고 원본과 단일 빌드 경로를 보존한다',t=>{
  const {root,project,args} = app(t);
  const file=join(project,'App.jsx');
  const before=readFileSync(file,'utf8');
  for (const bundler of ['vite','rspack']) {
    const out=join(root,bundler);
    run(0,...args,'--platform','android','--bundler',bundler,'--out',out);
    const manifest=read(join(out,'manifest.json'));
    assert.ok(manifest.chunks.every(c=>c.dependencies.every(d=>d.kind==='static')));
    assert.equal(readFileSync(file,'utf8'),before);
    const web=out+'-web';
    run(0,'build','--project',project,'--platform','web','--bundler',bundler,'--out',web);
    assert.ok(existsSync(join(web,'app.js')));
    assert.equal(existsSync(join(web,'manifest.json')),false);
  }
});

test('내장 ESM의 매니페스트와 각 객체는 원본 바이트와 일치한다',()=>{
  const graph=snapshot(files({
    'app.js':"import('./notes.js')",
    'notes.js':"export const text='한글'\r\n"
  }),'ios','net.example','runtime:test');
  const {target,payload}=embeddedSource(graph);
  const [manifest,objects]=JSON.parse(payload);
  assert.equal(manifest, JSON.stringify(graph.manifest));
  assert.deepEqual(JSON.parse(target),['net.example','runtime:test',createHash('sha256').update(manifest).digest('hex')]);
  assert.equal(objects.length,2);
  for (const [hex,source] of objects) {
    assert.deepEqual(graph.files.get('sha256:'+hex),Buffer.from(source));
    assert.equal(createHash('sha256').update(source).digest('hex'),hex);
  }
  graph.files.values().next().value[0]^=1;
  assert.throws(()=>embeddedSource(graph),{code:'BUILD'});
});

test('문서 프로젝트와 카운터의 그래프·청크 명령을 구별한다',t=>{
  const {root,project,args}=app(t);
  const out=join(root,'out');
  run(2,...args,'--platform','ios','--out',out,'--embed');
  run(2,'build','--platform','web','--project',project,'--out',out,'--chunks');
  writeFileSync(join(project,'spinon.json'),JSON.stringify({schemaVersion:1,renderer:'document',entry:'App.jsx'}));
  run(2,...args,'--platform','android','--out',out);
  run(2,'build','--platform','android','--project',project,'--out',out,'--chunks');
  assert.ok(!existsSync(out));
  writeFileSync(join(project,'App.jsx'),"export default function App(){return <button onClick={()=>import('./lazy.js')}>열기</button>}");
  writeFileSync(join(project,'lazy.js'),"globalThis.loaded=true");
  for (const bundler of ['vite','rspack']) {
    const dir=join(root,'web-'+bundler);
    const report=run(0,'build','--platform','web','--project',project,'--out',dir,'--bundler',bundler,'--chunks');
    assert.ok(report.chunks>1);
    assert.match(readFileSync(join(dir,'index.html'),'utf8'),/script type="module" src="\.\/app\.js"/);
    for (const {name,bytes,sha256} of report.files) {
      const data=readFileSync(join(dir,name));
      assert.equal(data.length,bytes);
      assert.equal(createHash('sha256').update(data).digest('hex'),sha256);
    }
  }
});
