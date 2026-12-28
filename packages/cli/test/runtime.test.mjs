import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { compile } from '../src/bundle.mjs';
import { runtimeReporter } from '../src/runtime.mjs';

function setup() {
  const events = [];
  const session = {
    generation:1,
    invalidate(){ events.push({type:'invalid'}); },
    record(type,info){ events.push({type,...info}); },
  };
  return {events,session};
}

test('앱 모듈의 콘솔 위치와 예외를 현재 세대의 원본으로만 연결한다', async t=>{
  const root = mkdtempSync(join(tmpdir(),'spinon-positions-'));
  t.after(()=>rmSync(root,{recursive:true,force:true}));
  writeFileSync(join(root,'App.jsx'),"import './dep.js'; export default function App(){return <button>0</button>}");
  for (const platform of ['web','android','ios']) {
    const {events,session} = setup();
    const run = async skip=>{
      writeFileSync(join(root,'dep.js'),'\n'.repeat(skip)+"console.warn('hidden-value');\n");
      const b = await compile(root,platform,'development');
      const lines = b.code.split('\n');
      const ix = lines.findIndex(l=>l.includes('hidden-value'));
      assert.ok(ix >= 0);
      const position = (ix+1)+' '+(lines[ix].indexOf('warn')+1);
      const reporter = runtimeReporter(session,b);
      reporter.report('warn 1 '+position);
      assert.deepEqual(events.at(-1),{type:'console',generation:session.generation,
        level:'warn',args:1,file:'dep.js',line:skip+1,column:9});
      return {b,reporter,position};
    };
    const a = await run(0);
    ++session.generation;
    const b = await run(2);
    assert.equal(a.b.code===b.b.code,true);
    assert.notEqual(a.b.report.files[1].sha256,b.b.report.files[1].sha256);
    a.reporter.report('exception 0 '+a.position);
    assert.equal(events.length,2);
    b.reporter.report('exception 0 '+b.position);
    assert.equal(events[2].type,'invalid');
    assert.equal(events[3].type,'runtime-error');
    assert.equal(events[3].line,3);
    b.reporter.report('debug 2 '+b.position);
    assert.equal(events.length,4);
    assert.ok(!JSON.stringify(events).includes('hidden-value'));
  }
});

test('잘못된 진단과 과도한 호출을 버리고 매핑을 추측하지 않는다', ()=>{
  const {session,events} = setup();
  const reporter = runtimeReporter(session,{code:'x\nunused',map:JSON.stringify({
    version:3,sources:['vendor/library.js'],names:[],mappings:'AAAA',
  })});
  for (const bad of [undefined,'custom 1 1 1','warn 1 1 1 details','log -2 1 1','debug 0 1 0\ninfo 1 1 1'])
    reporter.report(bad);
  assert.equal(events.length,0);
  for (let i=0; i<120; i++) reporter.report('info 2 '+(1+i%3)+' 1');
  assert.equal(events.length,100);
  assert.ok(events.every(e=>e.line===null && e.column===null && e.file===null));
  reporter.report('exception 0 0 0');
  assert.equal(events.at(-1).type,'runtime-error');
  assert.equal(reporter.failed,true);
});

test('모듈 원본은 그 세대의 순번으로만 조회하고 누락·범위 밖과 이전 세대를 구분한다',()=>{
  const {events,session}=setup();
  const files={'app.js':'console.info(1)','feature.js':'console.info(2)'};
  for (const key of Object.keys(files)) {
    files[key+'.map']=JSON.stringify({version:3,sources:[key+'.ts'],names:[],mappings:'AAAA'});
  }
  const reporter=runtimeReporter(session,{chunks:true,files,modules:['app.js','feature.js']});
  for (const [suffix,expected] of [['',null],[' 2',null],[' 0','app.js.ts'],[' 1','feature.js.ts']]) {
    reporter.report('info 1 1 1'+suffix);
    assert.equal(events.at(-1).file,expected);
  }
  reporter.report('warn 1 1 1 -1');
  reporter.report('warn 1 1 1 01');
  reporter.report('warn 1 1 1 2 more');
  assert.equal(events.length,4);
  session.generation++;
  reporter.report('exception 0 1 1 0');
  assert.equal(reporter.failed,false);
  assert.equal(events.length,4);
});
