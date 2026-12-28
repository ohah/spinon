// Vue와 Svelte를 각각 새 프로젝트로 만들고 같은 출석 기록 검사를 실행한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { verifyMatrix } from './html-results.mjs';

const [path,android,ios,socket,requested] = process.argv.slice(2);
const bundler = (android==='--verify' ? ios : requested) ?? 'vite';
assert.ok(['vite','rspack'].includes(bundler));
assert.ok(path && (android==='--verify' || (ios && socket)),'새 출력 경로와 전용 AVD·Simulator·idb 소켓 또는 결과 경로와 --verify를 지정하세요.');
const output = resolve(path);
const matrix = join(output,'matrix.json');
const frameworks = ['vue','svelte'];
function results(saved) {
  return frameworks.map(framework=>verifyMatrix(join(output,framework),framework,saved,bundler));
}
if (android==='--verify') {
  const saved=readFileSync(matrix);
  assert.deepEqual(results(saved),JSON.parse(saved));
} else {
  assert.match(android,/^emulator-\d+$/);
  assert.match(ios,/^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i);
  const cli = fileURLToPath(new URL('../src/main.mjs',import.meta.url));
  const run = (...args)=>execFileSync(process.execPath,args,{stdio:['ignore','pipe','inherit']});
  mkdirSync(output,{mode:0o700});
  const builds = join(output,'builds');
  mkdirSync(builds);
  for (const framework of frameworks) {
    const dir = join(output,framework);
    const project = join(builds,framework);
    mkdirSync(dir);
    const created = JSON.parse(run(cli,'create',project,'--framework',framework,'--json'));
    assert.equal(created.data.framework,framework);
    for (const [platform,id] of [['web','local'],['android',android],['ios',ios]]) {
      const out = project+'-'+platform;
      const result = JSON.parse(run(cli,'build','--project',project,'--bundler',bundler,'--out',out,'--platform',platform,'--json'));
      assert.equal(result.data.framework,framework);
      assert.equal(result.data.bundler,bundler);
      const script = fileURLToPath(new URL('./check-record.mjs',import.meta.url));
      console.log(framework,run(script,out,join(dir,platform+'-'+bundler),id,socket).toString().trim());
    }
  }
  writeFileSync(matrix,JSON.stringify(results(),null,2)+'\n',{flag:'wx'});
}
console.log(bundler,'SC-HTML-001 · Vue와 Svelte의 출석 기록 30단계 확인');
