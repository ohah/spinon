// 출석 기록의 여섯 프로덕션 빌드와 각 화면을 검증하고 마지막에만 종합 결과를 확정한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join,resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { combinations, verifyMatrix } from './html-results.mjs';

const [path,android,ios,socket] = process.argv.slice(2);
if (!path || (android!=='--verify' && (!ios || !socket))) {
  throw new Error('새 결과 폴더와 전용 AVD·Simulator 식별자, idb 소켓을 차례로 입력하세요. 보존 결과는 결과 폴더 다음에 --verify를 사용합니다.');
}
const output = resolve(path);
const cli = fileURLToPath(new URL('../',import.meta.url));
const project = join(cli,'examples/record');
const name = join(output,'matrix.json');
if (android==='--verify') {
  const saved=readFileSync(name);
  assert.deepEqual(verifyMatrix(output,undefined,saved),JSON.parse(saved));
} else {
  assert.match(android,/^emulator-\d+$/);
  assert.match(ios,/^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i);
  mkdirSync(output,{mode:0o700});
  const builds=join(output,'builds');
  mkdirSync(builds);
  // 실행 중 실패하면 이 조합까지의 빌드와 관찰값을 그대로 둔다.
  for (const [platform,bundler] of combinations) {
    const id={web:'local',android,ios}[platform];
    const label=platform+'-'+bundler;
    const dir=join(builds,label);
    const args=['build','--platform',platform,'--bundler',bundler,'--project',project,'--out',dir,'--json'];
    const report=execFileSync(process.execPath,[join(cli,'src/main.mjs'),...args],{stdio:['ignore','pipe','inherit'],maxBuffer:16*1024*1024});
    writeFileSync(join(builds,label+'.json'),report,{flag:'wx'});
    assert.equal(JSON.parse(report).ok,true);
    execFileSync(process.execPath,[join(cli,'scripts/check-record.mjs'),dir,join(output,label),id,socket],{stdio:'inherit'});
  }
  writeFileSync(name,JSON.stringify(verifyMatrix(output),null,2)+'\n',{flag:'wx'});
}
console.log('SC-HTML-001 · 여섯 빌드의 30단계 확인');
