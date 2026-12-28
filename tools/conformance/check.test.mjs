import assert from 'node:assert/strict';
import {test} from 'node:test';
import {cpSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {dirname,join} from 'node:path';
import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {fingerprint,catalog} from './catalog.mjs';

const root=fileURLToPath(new URL('../../',import.meta.url));
function workspace(t){
  const dir=mkdtempSync(join(tmpdir(),'spinon-conformance-'));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  return dir;
}
function check(cwd,...flags){
  const proc=spawnSync(process.execPath,['tools/conformance/check.mjs','--json',...flags],
    {cwd,encoding:'utf8',timeout:240000});
  assert.ifError(proc.error);
  assert.equal(proc.stderr,'');
  return {code:proc.status,...JSON.parse(proc.stdout)};
}

test('경로, 같은 길이의 훼손, 빈 폴더, 링크를 구별하고 설명은 제외한다',t=>{
  const dir=workspace(t);
  writeFileSync(join(dir,'README.md'),'설명');
  assert.throws(()=>fingerprint(dir));
  const a=join(dir,'record');
  writeFileSync(a,'A');
  const original=fingerprint(dir);
  writeFileSync(join(dir,'README.md'),'설명 수정');
  assert.deepEqual(fingerprint(dir),original);
  writeFileSync(a,'B');
  assert.notDeepEqual(fingerprint(dir),original);
  rmSync(a);
  writeFileSync(join(dir,'other'),'A');
  assert.notDeepEqual(fingerprint(dir),original);
  symlinkSync('other',a);
  assert.throws(()=>fingerprint(dir));
});

test('잘못된 옵션은 검사 전에 거부한다',()=>{
  assert.equal(check(root,'--unknown').code,1);
  assert.equal(check(root,'--strict','--strict').code,1);
});

test('보존 결과가 같아도 엄격 판정은 기본 글꼴 및 터치 차이를 반환한다',()=>{
  const saved=check(root);
  assert.equal(saved.code,0);
  assert.equal(saved.reproduced,true);
  assert.equal(saved.conformant,false);
  assert.deepEqual(saved.counts,{pass:12,fail:3,partial:3,blocked:5,na:1});
  assert.deepEqual(saved.rows.map(r=>r.id),catalog.map(r=>r.id));
  const strict=check(root,'--strict');
  assert.equal(strict.code,2);
  assert.deepEqual(strict.rows,saved.rows);
  assert.equal(strict.rows.reduce((n,r)=>n+r.files,0),820);
  assert.equal(strict.rows.reduce((n,r)=>n+r.checks,0),18);
});

test('빠진 자료와 실패한 검사기는 판정을 지우고 독립된 검사는 계속한다',t=>{
  const dir=workspace(t);
  const copy=file=>{
    mkdirSync(dirname(join(dir,file)),{recursive:true});
    cpSync(join(root,file),join(dir,file),{recursive:true});
  };
  copy('tools/conformance');
  copy('spec/0009-conformance-scenarios.md');
  for(const item of catalog.flatMap(s=>s.paths))copy(item);
  const missing=join(dir,catalog[1].paths[0],'web/1.png');
  rmSync(missing);
  // 실제 CLI 검사기는 원본 경로에서 읽되, 임시 경로에 표면 검사기를 넣지 않아 실행 실패를 유도한다.
  symlinkSync(join(root,'packages'),join(dir,'packages'),'dir');
  const result=check(dir,'--strict');
  assert.equal(result.code,1);
  assert.equal(result.reproduced,false);
  assert.equal(result.conformant,null);
  const failed=result.rows.filter(r=>r.error);
  assert.deepEqual(failed.map(x=>x.id),['SC-CSS-001','SC-LIFE-001']);
  assert.equal(failed[0].error,'기록 수 또는 해시 불일치');
  assert.equal(failed[1].error,'검사기 실패');
  assert.ok(failed.every(x=>!x.results));
  assert.equal(result.rows.at(-1).checks,1);
});
