import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { documentPreview } from '../src/native.mjs';
import { root, host } from '../src/common.mjs';

test('모바일 개발 문서에는 유효한 셸과 JS가 모두 필요하다', () => {
  for (const bad of ['', null, '\0', '\ud800']) {
    assert.throws(()=>documentPreview(bad,'ok'),{code:'BUILD'});
    assert.throws(()=>documentPreview('ok',bad),{code:'BUILD'});
  }
  assert.throws(()=>documentPreview('가'.repeat(349526),'ok'),{code:'BUILD'});
  assert.throws(()=>documentPreview('ok','x'.repeat(8388609)),{code:'BUILD'});
});

test('실제 개발 헤더는 UTF-8 길이와 전체 파일 경계를 검사한다',{skip:process.platform!=='darwin'},t=>{
  const dir = mkdtempSync(join(tmpdir(),'spinon-packet-'));
  t.after(()=>rmSync(dir,{force:true,recursive:true}));
  const bin = join(dir,'verify');
  const env = {...process.env};
  delete env.IPHONEOS_DEPLOYMENT_TARGET;
  const result = spawnSync('xcrun',['--sdk','macosx','clang++','-std=c++20','-DSPINON_CLI_PREVIEW=1',
    '-DSPINON_ENABLE_C04_RUNTIME_GPU=1','-I'+host,'-I'+join(root,'packages/cli/native'),
    join(root,'packages/cli/test/fixtures/document-reader.cc'),'-o',bin],{env,encoding:'utf8'});
  assert.equal(result.status,0,result.stderr);
  const packet = documentPreview('<main>한글</main>',"open('🙂')");
  const read = () => spawnSync(bin,[dir],{encoding:'utf8'});
  assert.equal(read().stdout,'shell\nscript');
  const file = join(dir,'document.bin');
  writeFileSync(file,packet);
  assert.equal(read().stdout,"<main>한글</main>\nopen('🙂')");
  for (const bad of [packet.subarray(0,11),packet.subarray(0,-1),Buffer.concat([packet,Buffer.of(32)]),
    Buffer.from(packet).fill(0,0,4),Buffer.from(packet).fill(255,4,8),Buffer.from(packet).fill(0,8,12),
    Buffer.from(packet).fill(0,packet.length-1)]) {
    writeFileSync(file,bad);
    assert.equal(read().status,1);
  }
});

test('관성 이동은 프레임 빈도와 무관하고 장시간 정지나 잘못된 속도에서 멈춘다',t=>{
  const dir = mkdtempSync(join(tmpdir(),'spinon-momentum-'));
  t.after(()=>rmSync(dir,{force:true,recursive:true}));
  const bin = join(dir,'verify');
  const env = {...process.env};
  delete env.IPHONEOS_DEPLOYMENT_TARGET;
  const result = spawnSync('c++',['-std=c++20','-I'+join(root,'packages/cli/native'),
    join(root,'packages/cli/test/fixtures/momentum.cc'),'-o',bin],{env,encoding:'utf8'});
  assert.equal(result.status,0,result.stderr);
  const run = spawnSync(bin,[],{encoding:'utf8'});
  assert.equal(run.status,0,run.stderr);
});
