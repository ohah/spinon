import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync,existsSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { build } from 'vite';
import { rspack } from '@rspack/core';
import { spinonVite,spinonRspack } from '../plugins.mjs';
import { buildWebChunks } from '../src/graph.mjs';
import { root } from '../src/common.mjs';

function fixture(t) {
  const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-plugin-')));
  const project=join(dir,'앱');
  cpSync(new URL('../examples/chunks',import.meta.url),project,{recursive:true});
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  return {project,dir};
}
const compile=config=>new Promise((resolve,reject)=>rspack(config,(e,s)=>e?reject(e):resolve(s)));
for (const [bundler,create,run] of [['vite',spinonVite,build],['rspack',spinonRspack,compile]]) {
  test(bundler+' 직접 빌드의 웹 청크와 원본 맵을 대조하고 재사용과 출력 충돌을 거부한다',async t=>{
    const {dir,project}=fixture(t);
    const plan=await create({project});
    const result=await run(plan.config);
    assert.ok(!existsSync(join(project,'dist')));
    const out=join(dir,'out');
    const web=await plan.write(result,out);
    const cli=await buildWebChunks(project,join(dir,'cli'),bundler);
    assert.deepEqual(web.files,cli.files);
    assert.ok(web.chunks>1);
    await assert.rejects(plan.write(result,join(dir,'again')),{code:'USAGE'});
    const next=await create({project});
    await assert.rejects(next.write(await run(next.config),out),{code:'PROJECT'});
    assert.deepEqual(JSON.parse(readFileSync(join(out,'report.json'))),web);
  });
  test(bundler+' 빌드한 CSS는 출력 직전에 원본을 바꿔도 섞이지 않는다',async t=>{
    const {dir,project}=fixture(t);
    const css=join(project,'theme.css');
    const original='p { color: green }';
    writeFileSync(css,original);
    writeFileSync(join(project,'App.jsx'),"import './theme.css';export default function App(){return <p/>}");
    const plan=await create({project});
    const result=await run(plan.config);
    writeFileSync(css,'p { color: red }');
    const out=join(dir,'out');
    const report=await plan.write(result,out);
    assert.equal(readFileSync(join(out,'theme.css'),'utf8'),original);
    assert.deepEqual(report.styleImports.map(s=>s.resourceId),['theme.css']);
  });
  test(bundler+' 지연 스타일과 소유 청크는 같은 빌드에서 수집한다',async t=>{
    const {dir,project}=fixture(t);
    writeFileSync(join(project,'App.jsx'),"export default function App(){return <button onClick={()=>import('./panel')}/>}");
    writeFileSync(join(project,'panel.js'),"import './late.css';globalThis.loaded=1;");
    const original='p { color: green }';
    writeFileSync(join(project,'late.css'),original);
    const plan=await create({project});
    const result=await run(plan.config);
    if (bundler==='vite') {
      // 한글 폴더의 실제 표기는 파일시스템에 따라 다르다. 다른 파일 이름을 임의로 합치지 않는다.
      const path=realpathSync.native(join(project,'panel.js'));
      const panels=[result].flat().flatMap(r=>r.output).filter(chunk=>chunk.facadeModuleId===path);
      assert.equal(panels.length,1);
      Object.defineProperty(panels[0],'facadeModuleId',{value:null});
    }
    writeFileSync(join(project,'late.css'),'p { color: red }');
    const out=join(dir,'out');
    const report=await plan.write(result,out);
    assert.equal(readFileSync(join(out,'late.css'),'utf8'),original);
    const [{chunkId,imports}]=report.deferredStyles;
    assert.deepEqual(imports.map(s=>s.resourceId),['late.css']);
    assert.notEqual(chunkId,'app.js');
    assert.match(readFileSync(join(out,chunkId),'utf8'),/loaded/);
  });
  test(bundler+' 다른 빌드 결과와 계산된 경로를 거부한다',async t=>{
    const {dir,project}=fixture(t);
    const target={project,platform:'ios',applicationId:'example',runtimeId:'dev'};
    const first=await create(target);
    const old=await run(first.config);
    await first.write(old,join(dir,'a'));
    writeFileSync(join(project,'label.js'),"export const label='changed'");
    const second=await create(target);
    await run(second.config);
    await assert.rejects(second.write(old,join(dir,'b')),{code:'BUILD'});
    assert.ok(!existsSync(join(dir,'b')));
    writeFileSync(join(project,'App.jsx'),"export default function App(){return <button onClick={()=>import(window.path)}/>}");
    const bad=await create(target);
    await assert.rejects(async()=>bad.write(await run(bad.config),join(dir,'bad')));
    assert.ok(!existsSync(join(dir,'bad')));
    await assert.rejects(create({...target,runtimeId:1}),{code:'USAGE'});
    await assert.rejects(create({...target,platform:'web'}),{code:'USAGE'});
    writeFileSync(join(project,'spinon.json'),JSON.stringify({entry:'App.jsx',schemaVersion:1}));
    await assert.rejects(create({project}),{code:'USAGE'});
  });
}

test('Vite는 개발 감시기와 같은 프로세스의 프로덕션 JSX에서 jsxDEV를 호출하지 않는다',t=>{
  const {project}=fixture(t);
  const script="import {developmentChunks} from './src/dev-chunks.mjs';"+
    "const result=await developmentChunks(process.argv[1],'web','vite');"+
    "if (result.files['app.js'].includes('jsxDEV')) process.exit(2)";
  const result=spawnSync(process.execPath,['--input-type=module','-e',script,project],
    {cwd:join(root,'packages/cli'),env:{...process.env,NODE_ENV:'development'},encoding:'utf8'});
  assert.equal(result.status,0,result.stderr);
});
