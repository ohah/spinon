// 실제 실행에 쓴 바이트를 별도 CLI 프로세스로 다시 빌드한 뒤 결과와 연결한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync,readFileSync,rmSync,writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join,resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { combinations,verifyMatrix } from './html-results.mjs';
import { digest,inspectDependencies } from './framework-dependencies.mjs';

const [mode,...args]=process.argv.slice(2);
const command=fileURLToPath(import.meta.url);
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const example=fileURLToPath(new URL('../examples/record',import.meta.url));
const read=path=>JSON.parse(readFileSync(path));

async function rebuild(framework,platform,bundler) {
  const dir=mkdtempSync(join(tmpdir(),'spinon-library-'));
  try {
    const react=framework==='react';
    const project=react?example:join(dir,'app');
    if (!react) execFileSync(process.execPath,[cli,'create',project,'--framework',framework]);
    const build=react
      ? await (await import('../src/bundle.mjs')).compile(project,platform,'production',bundler,false,'document')
      : await (await import('../src/frameworks.mjs')).compileFramework(project,platform,'production',framework,bundler);
    const {report}=build;
    const entry='App.'+(react?'jsx':framework);
    const map=JSON.parse(build.map);
    assert.equal(report.framework,react?undefined:framework);
    assert.equal(report.platform,platform);
    assert.equal(report.bundler,bundler);
    assert.equal(digest(map.sourcesContent[map.sources.indexOf(entry)]),digest(readFileSync(join(example,entry))));
    return {framework,platform,bundler,files:report.files,...inspectDependencies(framework,report,map)};
  } finally {
    rmSync(dir,{force:true,recursive:true});
  }
}

if (mode==='--rebuild') {
  const [framework,platform,bundler]=args;
  assert.ok(['vue','svelte','react'].includes(framework));
  assert.ok(combinations.some(([p,b])=>platform===p && bundler===b));
  process.stdout.write(JSON.stringify(await rebuild(framework,platform,bundler)));
} else {
  assert.ok(['--verify','--record'].includes(mode) && args.length===1,'--verify 또는 --record 다음에 결과 경로를 지정하세요.');
  const root=resolve(args[0]);
  const target=join(root,'dependencies.json');
  const rows=[];
  for (const framework of ['react','vue','svelte']) {
    const react=framework==='react';
    for (const compiler of react?['both']:['vite','rspack']) {
      const group=join(root,react?'react':compiler);
      const dir=react?group:join(group,framework);
      const saved=readFileSync(join(group,'matrix.json'));
      const matrix=JSON.parse(saved);
      const summary=verifyMatrix(dir,react?undefined:framework,saved,react?'vite':compiler);
      assert.deepEqual(summary,react?matrix:matrix[framework==='vue'?0:1]);
      if (!react) assert.equal(matrix.length,2);
      for (const {platform,bundler,report} of summary.results) {
        const result=read(join(dir,platform+'-'+bundler,'result.json'));
        const env={...process.env};
        delete env.NODE_ENV;
        const row=JSON.parse(execFileSync(process.execPath,[command,'--rebuild',framework,platform,bundler],{env}));
        assert.deepEqual(row.files,result.files,framework+' '+platform+' '+bundler);
        rows.push({...row,observationSha256:report});
      }
    }
  }
  assert.equal(rows.length,18);
  assert.equal(new Set(rows.map(r=>[r.framework,r.platform,r.bundler].join('/'))).size,18);
  const result={version:'0.1.0-draft',scenario:'SC-HTML-001',rows};
  if (mode==='--record') writeFileSync(target,JSON.stringify(result,null,2)+'\n',{flag:'wx'});
  else assert.deepEqual(result,read(target));
  console.log('J18 · 18개 독립 빌드의 54개 파일과 실행 90단계 확인');
}
