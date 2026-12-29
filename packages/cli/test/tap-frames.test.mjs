import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {mkdtempSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {host,root} from '../src/common.mjs';

test('개발용 표면 제출 기록은 16개만 보관하고 초과와 쓰기 실패를 구분한다',
  {skip:process.platform!=='darwin'},t=>{
    const dir=mkdtempSync(join(tmpdir(),'spinon-frames-'));
    t.after(()=>rmSync(dir,{force:true,recursive:true}));
    const bin=join(dir,'probe');
    const build=spawnSync('xcrun',['--sdk','macosx','clang++','-std=c++20','-Werror',
      '-DSPINON_CLI_PREVIEW=1','-DSPINON_CLI_FRAME_PROBE=1','-DSPINON_ENABLE_C04_RUNTIME_GPU=1',
      '-I'+host,'-I'+join(root,'crates/spinon-ffi/include'),'-I'+join(root,'packages/cli/native'),
      join(root,'packages/cli/test/fixtures/tap-frames.cc'),'-o',bin],{encoding:'utf8'});
    assert.equal(build.status,0,build.stderr);
    const run=spawnSync(bin,[dir],{encoding:'utf8'});
    assert.equal(run.status,0,run.stderr);
    const lines=run.stdout.trim().split('\n');
    assert.equal(lines.length,29);
    const expected=[];
    for (const [i,line] of lines.slice(0,18).entries()) {
      if(i<16)expected.push(i===0?[3,1]:[3,i+1,7,8,9,1,3,4,12]);
      assert.deepEqual(JSON.parse(line),[run.pid,i>=16,expected]);
    }
    const refusals=[];
    for(const [i,line] of lines.slice(18,28).entries()){
      if(i<8)refusals.push([1,i+1,i+2,-(i+1)]);
      assert.deepEqual(JSON.parse(line),[run.pid,i>=8,[[4,1]],refusals]);
    }
    assert.deepEqual(JSON.parse(lines[28]),
      [run.pid,false,[[5,1],[5,2,7,8,9,1,3,4,12]],[[1,1,2,-11]]]);
  });
