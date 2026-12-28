import assert from 'node:assert/strict';
import { spawnSync, spawn } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { once } from 'node:events';
import { documentPreview, stylePacket, refreshPacket, issueText } from '../src/native.mjs';
import { root, host } from '../src/common.mjs';

test('모바일 개발 문서에는 유효한 셸과 JS가 모두 필요하다', () => {
  for (const bad of ['', null, '\0', '\ud800']) {
    assert.throws(()=>documentPreview('ok','ok',bad),{code:'BUILD'});
    assert.throws(()=>documentPreview(bad,'ok'),{code:'BUILD'});
    assert.throws(()=>documentPreview('ok',bad),{code:'BUILD'});
  }
  assert.throws(()=>documentPreview('ok','ok','한'.repeat(10923)),{code:'BUILD'});
  assert.throws(()=>documentPreview('가'.repeat(349526),'ok'),{code:'BUILD'});
  assert.throws(()=>documentPreview('ok','x'.repeat(8388609)),{code:'BUILD'});
});

test('실제 개발 헤더는 UTF-8 길이와 전체 파일 경계를 검사한다',{skip:process.platform!=='darwin'},async t=>{
  const dir = mkdtempSync(join(tmpdir(),'spinon-packet-'));
  t.after(()=>rmSync(dir,{force:true,recursive:true}));
  const bin = join(dir,'verify');
  const env = {...process.env};
  delete env.IPHONEOS_DEPLOYMENT_TARGET;
  const result = spawnSync('xcrun',['--sdk','macosx','clang++','-std=c++20','-DSPINON_CLI_PREVIEW=1',
    '-DSPINON_ENABLE_C04_RUNTIME_GPU=1','-I'+host,'-I'+join(root,'packages/cli/native'),
    join(root,'packages/cli/test/fixtures/document-reader.cc'),'-o',bin],{env,encoding:'utf8'});
  assert.equal(result.status,0,result.stderr);
  for (const css of ['', 'p {color:red} /* 한글 */', null]) {
    const reader = spawn(bin,[dir,'style']);
    const exit = once(reader,'exit');
    const [line] = await once(reader.stdout,'data');
    const pid = Number(line.toString().trim());
    const data = stylePacket(css??'stale',css===null ? pid+1 : pid,37);
    writeFileSync(join(dir,'trace.txt.css'),data);
    let received = '';
    reader.stdout.setEncoding('utf8');
    reader.stdout.on('data',text=>received+=text);
    reader.stdin.end('1');
    assert.equal((await exit)[0],css===null ? 1 : 0);
    if (css!==null) assert.equal(received,'37\n'+css);
  }
  const js = "const label = '새 제목';";
  for (const edit of ['valid','pid','magic','truncated','extra','nul']) {
    const reader = spawn(bin,[dir,'script']);
    const exit = once(reader,'exit');
    const [line] = await once(reader.stdout,'data');
    const pid = Number(line.toString().trim());
    let data = refreshPacket(js,edit === 'pid' ? pid + 1 : pid,37);
    if (edit === 'magic') data = stylePacket(js,pid,37);
    if (edit === 'truncated') data = data.subarray(0,-1);
    if (edit === 'extra') data = Buffer.concat([data,Buffer.from('!')]);
    if (edit === 'nul') data[16] = 0;
    writeFileSync(join(dir,'trace.txt.js'),data);
    let received = '';
    reader.stdout.setEncoding('utf8');
    reader.stdout.on('data',text=>received+=text);
    reader.stdin.end('1');
    assert.equal((await exit)[0],edit === 'valid' ? 0 : 1);
    assert.equal(received,edit === 'valid' ? '37\n'+js : '');
  }
  for (const sample of ['스타일 오류\nApp.css', '표시하지 않음\0','x'.repeat(513),null]) {
    const reader = spawn(bin,[dir,'issue']);
    const exit = once(reader,'exit');
    const [line] = await once(reader.stdout,'data');
    const pid = Number(line.toString().trim());
    writeFileSync(join(dir,'trace.txt.issue'),String(sample ? pid : pid+1)+'\n'+(sample ?? 'stale'));
    let result = '';
    reader.stdout.setEncoding('utf8');
    reader.stdout.on('data',v=>result+=v);
    reader.stdin.end('1');
    assert.equal((await exit)[0],0);
    assert.equal(result,sample?.startsWith('스타일') ? sample : '');
  }
  const packet = documentPreview('<main>한글</main>',"open('🙂')");
  const read = () => spawnSync(bin,[dir],{encoding:'utf8'});
  assert.equal(read().stdout,'shell\nscript');
  const file = join(dir,'document.bin');
  const graph=documentPreview('문서','본문','대상');
  const readGraph=()=>spawnSync(bin,[dir,'graph'],{encoding:'utf8'});
  writeFileSync(file,graph);
  assert.equal(read().status,1);
  assert.equal(readGraph().stdout,'문서\n본문\n대상');
  for (const bad of [packet,graph.subarray(0,15),graph.subarray(0,-1),Buffer.concat([graph,Buffer.of(10)]),
    Buffer.from(graph).fill(0,12,16),Buffer.from(graph).fill(255,12,16),Buffer.from(graph).fill(0,graph.length-1)]) {
    writeFileSync(file,bad);
    assert.equal(readGraph().status,1);
  }
  writeFileSync(file,packet);
  assert.equal(read().stdout,"<main>한글</main>\nopen('🙂')");
  for (const bad of [packet.subarray(0,11),packet.subarray(0,-1),Buffer.concat([packet,Buffer.of(32)]),
    Buffer.from(packet).fill(0,0,4),Buffer.from(packet).fill(255,4,8),Buffer.from(packet).fill(0,8,12),
    Buffer.from(packet).fill(0,packet.length-1)]) {
    writeFileSync(file,bad);
    assert.equal(read().status,1);
  }
});

test('모바일 오류 화면에는 종류와 검증한 원본 파일 위치만 표시한다',()=>{
  assert.equal(issueText(null),'');
  const error = {code:'RUNTIME',message:'PRIVATE',file:'src/검색.tsx',line:4,column:9};
  assert.equal(issueText(error).split('\n')[0],'실행 오류  ·  검색.tsx:4:9');
  assert.equal(issueText({code:'PROJECT',details:{file:'unknown'}}).split('\n')[0],'스타일 오류  ·  App.css');
  for (const file of ['/tmp/private/App.jsx','../App.jsx','dir/../App.jsx','a\nb.jsx','x\u202e.jsx','C:\\hidden.jsx','x'.repeat(301)+'.jsx']) {
    assert.equal(issueText({...error,file}).split('\n')[0],'실행 오류');
  }
  assert.equal(issueText({code:'BUILD',details:{file:'App.jsx',line:0,column:7}}).split('\n')[0],'빌드 오류  ·  App.jsx');
  for (const file of ['App.vue','App.svelte']) {
    assert.equal(issueText({code:'BUILD',details:{file,line:4,column:1}}).split('\n')[0],'빌드 오류  ·  '+file+':4:1');
  }
  assert.doesNotMatch(issueText(error),/PRIVATE|src/);
});

test('개발 스타일은 대상 프로세스와 교체 번호 및 문자열 경계를 검증한다',()=>{
  for (const args of [['',0,2],['',1,-1],['',1,2**32],['</STYLE>',1,2],['\0',1,2],['가'.repeat(349526),1,2]]) {
    assert.throws(()=>stylePacket(...args),{code:'BUILD'});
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

test('React 교체 요청은 유효한 스크립트와 프로세스 및 요청 번호만 받는다', () => {
  for (const bad of ['', null, '\0', '\ud800', 'x'.repeat(8388609)]) {
    assert.throws(()=>refreshPacket(bad,1,1),{code:'BUILD'});
  }
  for (const bad of [-1, 0, 1.2, NaN, 2**32]) {
    assert.throws(()=>refreshPacket('ok',bad,1),{code:'BUILD'});
    assert.throws(()=>refreshPacket('ok',1,bad),{code:'BUILD'});
  }
});
