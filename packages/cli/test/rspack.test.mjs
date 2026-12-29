import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync, readFileSync, writeFileSync, readdirSync, mkdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { SourceMap } from 'node:module';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { compile } from '../src/bundle.mjs';
import { root } from '../src/common.mjs';

const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const run=(...args)=>spawnSync(process.execPath,[cli,...args,'--json'],{encoding:'utf8',timeout:30000});

function project(t) {
  const parent=mkdtempSync(join(tmpdir(),'spinon-rspack-'));
  t.after(()=>rmSync(parent,{recursive:true,force:true}));
  const dir=join(parent,'새 프로젝트');
  assert.equal(run('create',dir).status,0);
  return dir;
}

test('경로·대상을 바꿔도 단일 Rspack 산출물과 JSX 위치가 일치한다',async t=>{
  const a=project(t), parent=project(t), b=join(parent,'nested','copy');
  mkdirSync(b,{recursive:true});
  writeFileSync(join(b,'App.jsx'),readFileSync(join(a,'App.jsx')));
  writeFileSync(join(a,'rspack.config.mjs'),"throw Error('사용자 설정 실행')");
  writeFileSync(join(a,'.swcrc'),"invalid");
  for (const mode of ['development','production']) {
    for (const platform of ['web','ios']) {
      const one=await compile(a,platform,mode,'rspack');
      const two=await compile(b,platform==='web'?'web':'android',mode,'rspack');
      assert.deepEqual(one.report.files,two.report.files);
      assert.equal(one.report.bundler,'rspack');
      assert.deepEqual(one.report.modules,one.report.modules.toSorted());
      assert.deepEqual(two.report.modules,one.report.modules);
      assert.equal(one.report.files.length,platform==='web'?3:2);
      assert.equal(one.report.modules.some(s=>s.startsWith('vendor/react-dom/')),platform==='web');
      assert.equal(one.report.modules.some(s=>s.startsWith('vendor/react-reconciler/')),platform!=='web');
      for (const path of [a,b,root,root.slice(1)]) {
        assert.ok(!one.code.includes(path) && !one.map.includes(path) && !one.report.modules.some(m=>m.includes(path)));
      }
      const lines=one.code.split('\n');
      const line=lines.findIndex(l=>l.includes('function App('));
      assert.ok(line>=0);
      const loc=new SourceMap(JSON.parse(one.map)).findEntry(line,lines[line].indexOf('App'));
      assert.equal(loc.originalSource,'App.jsx');
      assert.equal(loc.originalLine,2);
    }
  }
  assert.deepEqual(readdirSync(b),['App.jsx']);
});

test('Rspack 출력 형식, 진단과 별도 청크·에셋·미지원 옵션 거부',async t=>{
  const d=project(t), dest=join(d,'bundle');
  const build=(bundler)=>run('build','--project',d,'--out',dest,'--bundler',bundler);
  assert.equal(build('unknown').status,2);
  const valid=build('rspack');
  assert.equal(valid.status,0,valid.stdout+valid.stderr);
  const report=JSON.parse(readFileSync(join(dest,'report.json')));
  assert.equal(report.bundler,'rspack');
  assert.deepEqual(report.files,JSON.parse(valid.stdout).data.files);
  assert.deepEqual(readdirSync(dest).sort(),['app.js','app.js.map','index.html','report.json']);
  assert.equal(build('rspack').status,3);
  const edit=code=>writeFileSync(join(d,'App.jsx'),code);
  const compileApp=()=>compile(d,'android','development','rspack');
  edit("export default function App(){return <button>;}");
  await assert.rejects(compileApp(),e=>e.code==='BUILD' && e.details.file==='App.jsx' &&
    e.details.line===1 && e.details.column===46);
  edit("import fs from 'node:fs'; export default function App(){return <button>0</button>}");
  await assert.rejects(compileApp(),e=>e.code==='BUILD' && e.details.api==='node:fs');
  edit("export default function App(){return <button>{window.document?1:0}</button>}");
  assert.equal((await compileApp()).report.diagnostics[0].api,'window');
  writeFileSync(join(d,'other.js'),'export default 1');
  writeFileSync(join(d,'other.css'),'button { color: red; }');
  for (const preamble of ["import('./other.js');","import './other.css';","import './missing';"]) {
    edit(preamble+' export default function App(){return <button>0</button>}');
    await assert.rejects(compileApp(),e=>e.code==='BUILD' && !JSON.stringify(e.details).includes(d));
  }
});
