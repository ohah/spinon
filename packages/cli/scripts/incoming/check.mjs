import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync,rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { runInNewContext } from 'node:vm';

const dir=mkdtempSync(join(tmpdir(),'spinon-incoming-'));
try {
  const fixture='packages/cli/scripts/incoming';
  const output=join(dir,'check');
  execFileSync('xcrun',['clang++','-std=c++20','-DSPINON_ENABLE_C04_RUNTIME_GPU=1',
    '-DSPINON_LINKS=1','-Ipackages/cli/native','-I'+fixture,'-Icrates/spinon-ffi/include',
    join(fixture,'check.cc'),'-o',output]);
  const js=execFileSync(output,[],{encoding:'utf8'});
  const calls=[];
  runInNewContext(js,{[Symbol.for('spinon.router.receive')]:(...args)=>calls.push(args)});
  assert.deepEqual(calls,[["/feed?q=');throw('data",true]]);
  console.log('스킴·호스트·길이·경로 이스케이프와 한 번 전달 확인');
} finally {rmSync(dir,{recursive:true,force:true});}
