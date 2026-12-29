import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { androidTreeRead } from '../src/native.mjs';

function run(t,prepare,input=''){
  const cwd=mkdtempSync(join(tmpdir(),'spinon-read-'));
  t.after(()=>rmSync(cwd,{recursive:true,force:true}));
  assert.ok(!androidTreeRead.includes("'"));
  return spawnSync('sh',['-c',prepare+'\n'+androidTreeRead],{cwd,input,encoding:'utf8'});
}

test('존재 검사와 열기 사이에 장면이 사라지면 다음 제출을 기다린다',t=>{
  const result=run(t,`set -u
mkdir files || exit 37
printf 'test' >files/trace.txt.tree
test() {
  command test "$@"
  result=$?
  if [ "$1" = -f ]; then rm files/trace.txt.tree || exit 21; fi
  return "$result"
}
`);
  assert.equal(result.status,0,result.stderr);
  assert.equal(result.stdout,'');
});

test('미제출과 빈 파일, 새 장면의 본문과 상한을 보존한다',t=>{
  for(const body of [null,'','[123,1,"$(exit 31)"]','x'.repeat(65536),'x'.repeat(70000)]){
    const result=run(t,'mkdir files'+(body===null?'':' && cat >files/trace.txt.tree'),body??'');
    assert.equal(result.status,0,result.stderr);
    assert.equal(result.stdout,(body??'').slice(0,65537));
  }
});

test('이미 연 파일의 부분 실패를 무효화와 혼동하지 않는다',t=>{
  for(const after of [':','rm files/trace.txt.tree']){
    const result=run(t,`mkdir files && echo ok >files/trace.txt.tree
head(){ printf partial; ${after}; return 42; }`);
    assert.equal(result.status,42);
  }
});
