import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync, existsSync } from 'node:fs';
import { SourceMap } from 'node:module';
import { compile } from '../src/bundle.mjs';
import { select } from '../src/common.mjs';
import { publish, query } from '../src/session.mjs';

const cli = fileURLToPath(new URL('../src/main.mjs',import.meta.url));
function work(t) {
  const directory = mkdtempSync(join(tmpdir(),'spinon-case-'));
  t.after(()=>rmSync(directory,{recursive:true,force:true}));
  return directory;
}

function call(status, ...args) {
  const r = spawnSync(process.execPath,[cli,...args,'--json'],{encoding:'utf8',timeout:20000});
  assert.equal(r.status,status,r.stderr+r.stdout);
  assert.equal(r.stderr,'');
  const packet = JSON.parse(r.stdout);
  assert.equal(packet.schemaVersion,1);
  assert.equal(packet.ok,status===0);
  assert.ok(packet.version);
  return packet.ok ? packet.data : packet.error;
}

test('프로젝트·출력 경로를 보존하고 인자·빌드 실패를 구분한다', t => {
  const base=work(t), dir=join(base,'새 프로젝트'), out=join(base,'웹');
  call(0,'create',dir);
  const code=readFileSync(join(dir,'App.jsx'),'utf8');
  assert.equal(call(3,'create',dir).code,'PROJECT');
  assert.equal(readFileSync(join(dir,'App.jsx'),'utf8'),code);
  assert.equal(call(2,'dev','--platform','wrong').code,'USAGE');
  call(2,'doctor','--platform','web','--platform','ios');
  call(2,'build');
  call(3,'build','--project',base,'--out',out);
  call(0,'build','--project',dir,'--out',out);
  call(3,'build','--project',dir,'--out',out);
  const original=readFileSync(join(out,'app.js'));
  writeFileSync(join(dir,'App.jsx'),code.replace('</button>','</div>'));
  const failure=call(6,'build','--project',dir,'--out',join(base,'failed'));
  assert.equal(failure.details.file,'App.jsx');
  assert.equal(failure.details.line,5);
  assert.ok(failure.details.column>0);
  assert.ok(!JSON.stringify(failure).includes(base));
  assert.ok(!existsSync(join(base,'failed')));
  assert.deepEqual(readFileSync(join(out,'app.js')),original);
});

test('진단은 읽기 전용이며 여러 대상 중 임의 선택을 막는다', t => {
  assert.equal(call(0,'version').version,'0.1.0');
  assert.equal(call(0,'doctor','--platform','web').results[0].ready,true);
  assert.equal(call(0,'devices','--platform','web').devices[0].id,'local');
  assert.equal(call(8,'logs','--session','missing').code,'STALE');
  const list=['a','b'].map(id=>({id,state:'ready'}));
  assert.throws(()=>select(list),{code:'DEVICE'});
  assert.equal(select(list,'b').id,'b');
  assert.throws(()=>select(list,'z'),{code:'DEVICE'});
  assert.throws(()=>select([{id:'a',state:'offline'}],'a'),{code:'DEVICE'});
  const base=work(t);
  const r=spawnSync(process.execPath,[cli,'doctor','--platform','android','--json'],{
    env:{...process.env,ANDROID_SDK_ROOT:base},encoding:'utf8',timeout:20000});
  assert.equal(r.status,4);
  assert.equal(JSON.parse(r.stdout).error.code,'TOOLCHAIN');
  assert.ok(!existsSync(join(base,'platform-tools')));
});

test('빌드 위치와 모바일 대상이 달라도 번들·소스맵을 재현한다', async t => {
  const dirs=[work(t),work(t)].map((d,i)=>join(d,i ? '다른 예제' : 'one'));
  for (const dir of dirs) call(0,'create',dir);
  const android=await compile(dirs[0],'android','development');
  const ios=await compile(dirs[1],'ios','development');
  assert.deepEqual(android.report.files,ios.report.files);
  assert.ok(!android.code.includes(dirs[0]) && !android.map.includes(dirs[0]));
  const lines=android.code.split('\n');
  const line=lines.findIndex(text=>text.includes('function App('));
  assert.ok(line>=0);
  const entry=new SourceMap(JSON.parse(android.map)).findEntry(line,lines[line].indexOf('App'));
  assert.equal(entry.originalSource,'App.jsx');
  assert.equal(entry.originalLine,2);
  const web=await compile(dirs[0],'web','production');
  assert.ok(web.report.modules.some(m=>m.endsWith('react-dom-client.production.js')));
  assert.ok(!web.report.modules.some(m=>m.includes('react-reconciler')));
  assert.ok(!android.report.modules.some(m=>m.includes('react-dom/')));
});

test('세션·리비전·노드와 로그 수명 및 재시작 경계를 유지한다', () => {
  let session;
  const s=publish({platform:'web',id:'local'},'web',e=>{session=e.session;});
  const report={buildMs:3,files:[{bytes:1,sha256:'x'}]};
  try {
    s.build(report);
    s.frame({node:1,value:0});
    const opts={session,revision:'1',node:'1'};
    assert.equal(call(0,'inspect','node','1','--session',session,'--revision','1').nodes[0].value,0);
    assert.throws(()=>query('inspect',{...opts,node:'2'}),{code:'STALE'});
    s.build(report);
    assert.throws(()=>query('inspect',opts),{code:'STALE'});
    s.frame({node:1,value:7});
    assert.throws(()=>query('inspect',opts),{code:'STALE'});
    assert.equal(query('profile',{session}).builds.length,2);
    assert.equal(query('logs',{session,limit:2}).events.length,2);
    assert.throws(()=>query('logs',{session,limit:'101'}),{code:'USAGE'});
  } finally {s.close();}
  assert.throws(()=>query('inspect',{session}),{code:'STALE'});
});

test('문서 프로젝트 설정을 build와 analyze가 읽고 미지원 경로는 미리 거절한다', t => {
  const base=work(t), dir=join(base,'문서 앱'), web=join(base,'web'), out=join(base,'out');
  assert.equal(call(0,'create',dir,'--renderer','document').renderer,'document');
  call(3,'create',dir,'--renderer','document');
  call(0,'build','--project',dir,'--out',web);
  assert.equal(JSON.parse(readFileSync(join(web,'report.json'))).renderer,'document');
  assert.ok(readFileSync(join(web,'index.html'),'utf8').includes(readFileSync(join(dir,'App.css'),'utf8')));
  call(2,'dev','--project',dir,'--platform','android','--port','0');
  call(2,'dev','--project',dir,'--platform','ios','--renderer','bad');
  call(2,'graph','--project',dir,'--platform','ios','--out',out,'--app-id','sample','--runtime-id','sample');
  const result=call(0,'analyze','--project',dir,'--out',out,'--platform','ios');
  assert.equal(result.totals.html.bytes, readFileSync(join(out,'shell.html')).length);
  writeFileSync(join(dir,'spinon.json'),'{"schemaVersion":1,"entry":"App.jsx","renderer":"bad"}');
  call(3,'build','--project',dir,'--out',join(base,'bad'));
});

test('지원하지 않는 프레임워크로 프로젝트 폴더를 남기지 않는다', t => {
  const dir=join(work(t),'없음');
  call(2,'create',dir,'--framework','unknown');
  assert.equal(existsSync(dir),false);
});

for (const bundler of ['vite','rspack']) for (const framework of ['vue','svelte']) {
  test(bundler+' '+framework+' 프로젝트를 저장소 밖에서 생성하고 원본·CSS·PNG와 대상별 모듈을 확인한다',async t=>{
    const {compileFramework} = await import('../src/frameworks.mjs');
    const parent=work(t), dir=join(parent,'참가 기록'), out=join(parent,'외부 출력');
    const entry='App.'+framework;
    assert.equal(call(0,'create',dir,'--framework',framework).entry,entry);
    call(3,'create',dir,'--framework',framework);
    const build=['build','--project',dir,'--out',out,'--bundler',bundler];
    call(2,'dev','--project',dir,'--pick');
    call(2,'dev','--project',dir,'--bundler','rspack','--pick');
    call(2,'graph','--project',dir,'--platform','ios','--out',out,'--app-id','org.test','--runtime-id','v1');
    assert.equal(existsSync(out),false);
    assert.equal(call(0,...build).framework,framework);
    call(3,...build);
    const report=JSON.parse(readFileSync(join(out,'report.json')));
    assert.equal(report.framework,framework);
    assert.equal(report.bundler,bundler);
    assert.equal(report.execution,'browser');
    assert.ok(!report.modules.includes('spinon/renderer.mjs'));
    const source = readFileSync(join(dir,entry),'utf8');
    const info = await compileFramework(dir,'android','production',framework,bundler);
    const map = JSON.parse(info.map);
    assert.equal(map.sourcesContent[map.sources.indexOf(entry)],source);
    assert.ok(map.sources.includes('spinon/renderer.mjs'));
    assert.ok(map.sources.includes('spinon/'+framework+'/document.mjs'));
    assert.ok(!map.sources.some(file=>file.startsWith('/') || file.includes('spinon-case-') || file.includes('../')));
    assert.ok(!info.report.modules.some(file=>file.includes('react-reconciler/') || file.includes('@vue/runtime-dom/')));
    const analysis = call(0,'analyze','--project',dir,'--out',join(parent,'분석'),'--platform','ios','--bundler',bundler);
    assert.equal(analysis.bundler,bundler);
    assert.equal(analysis.embedded.totals.image.count,1);
    assert.equal(analysis.embedded.totals.stylesheet.count,1);
    const config=join(dir,'spinon.json');
    writeFileSync(config,JSON.stringify({schemaVersion:1,framework,renderer:'document',entry:'App.jsx'}));
    call(3,...build.slice(0,3),'--out',join(parent,'다른 경로'));
  });
  test(bundler+' '+framework+' 컴포넌트 진단은 원래 스크립트 줄을 사용하고 잘못된 입력은 거절한다',async t=>{
    const {compileFramework} = await import('../src/frameworks.mjs');
    const dir=join(work(t),'앱'), entry='App.'+framework;
    call(0,'create',dir,'--framework',framework);
    const path=join(dir,entry), original=readFileSync(path,'utf8');
    const withScript=text=>writeFileSync(path,original.replace('\n','\n'+text+'\n'));
    const compile=()=>compileFramework(dir,'ios','production',framework,bundler);
    withScript('console.log(window);');
    const {report}=await compile();
    assert.ok(report.diagnostics.some(item=>item.api==='window' && item.line===2 && item.file===entry));
    withScript("import fs from 'node:fs';");
    await assert.rejects(compile(),error=>error.code==='BUILD' && error.details.kind==='node-module' && error.details.line===2);
    const local=join(dir,'node_modules','magic-string');
    mkdirSync(local,{recursive:true});
    writeFileSync(join(local,'package.json'),JSON.stringify({name:'magic-string',main:'index.js'}));
    writeFileSync(join(local,'index.js'),"export default 'spinon-project-local-value';");
    withScript("import local from 'magic-string'; console.log(local);");
    assert.ok((await compile()).code.includes('spinon-project-local-value'));
    writeFileSync(join(dir,'part.js'),'export default 42');
    withScript("void import('./part.js');");
    await assert.rejects(compile(),error=>error.code==='BUILD');
    writeFileSync(path,original+'<style>button {display:none}</style>');
    await assert.rejects(compile(),error=>error.code==='BUILD' && error.details.file===entry);
    writeFileSync(path,'<script>');
    await assert.rejects(compile(),error=>error.code==='BUILD' && error.details.file===entry);
  });
}
