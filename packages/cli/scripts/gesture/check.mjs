import assert from 'node:assert/strict';
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {basename,dirname,join,resolve} from 'node:path';
import {digest} from '../../src/graph-files.mjs';

const [path,mode,base,chrome]=process.argv.slice(2);
const dir=resolve(path);
const inputs=['App.jsx','App.css','spinon.json','mobile.mjs','Inspector.java','android.sh','Touch.swift','ios.sh',
  'web.mjs','../android-link/check.sh','../android-link/AndroidManifest.xml','../rotation/project.yml',
  '../../native/SpinonActivity.java','../../native/ios.mm'];
// 교체 방지 첫 관찰은 그때의 네이티브 소스 두 개를 고정해서 대조한다.
// 연속 입력의 첫 관찰은 Android 대기열 변경 전의 호스트를 썼다.
// 검사기를 링크한 임시 저장소에서도 그 저장소 안의 정해진 경로만 과거 자료로 인정한다.
const evidence=resolve(dirname(process.argv[1]),'../../../../spec/internal/evidence');
const archived=name=>mode==='--verify'&&['vite','rspack'].includes(basename(dir))&&dirname(dir)===join(evidence,name);
const previous=archived('s08-touch-2026-12-28');
if(!previous)inputs.push('../../native/android.cc','../../native/app.h',
  '../../../../crates/spinon-ffi/src/runtime_gpu/tap_history.rs');
const source=Object.fromEntries(inputs.map(file=>[file,digest(readFileSync(new URL(file,import.meta.url)))]));
if(previous)Object.assign(source,{
  '../../native/SpinonActivity.java':'b5807c0f0cd0a6485be7d1f6665bd8c3b6094a924396d6c2c05c5fc9bdd9d99b',
  '../../native/ios.mm':'648ac0d72f3034a59eadaff76d4772e15f2501263e724284449c87080fd95fcb',
});
// WebView를 넣기 전에 얻은 두 관찰은 당시의 호스트를 그대로 대조한다.
const burst=archived('e07-burst-touch-2026-12-29');
const early=burst||archived('e07-touch-2026-12-29');
if(early){
  source['../../native/SpinonActivity.java']=burst
    ?'e43713bcb33c38e664e4705e7d7b24951be9d67247cc155ab03fe45c50c49a36'
    :'a25419d9845994f2d2b51318be6166cd68ed9143cd6188d410cd75023ff05fe2';
  source['../../native/ios.mm']='3ff3aba4d3394ed53001e9a3f52e6ce5d341e66ad0b8c9d5c02edfa36fe9c6df';
}else if(!previous){
  for(const name of ['../../native/SpinonLocalPage.java','../../native/local_page.h']){
    source[name]=digest(readFileSync(new URL(name,import.meta.url)));
  }
}
// 키보드 힌트를 넣기 전의 D01 기록에만 당시의 두 호스트 지문을 사용한다.
const localPage=archived('d01-local-page-2026-12-29/gesture');
if(localPage){
  source['../../native/SpinonActivity.java']='f4fd8061ca6c2cef065a2dbddfecedbd4a6bd51a6d80a82ded374cd53a06f308';
  source['../../native/ios.mm']='fb1d1bad3dfb7e9b38cad68687af7cc76d6c4e84b3269e3d8ddfb2f9779cb552';
}
// 네 수집본은 문서 네 장을 보관하던 시점의 구현이다. 새 수집과 외부 사본은 현재 지문을 요구한다.
if(early||localPage||archived('e07-ios-burst-2026-12-29/gesture')){
  source['../../../../crates/spinon-ffi/src/runtime_gpu/tap_history.rs']=
    '376d51a6fbe9f29d6f8bcb325dbab015d228e8e414bcf8440d451585217bf28b';
}
if(archived('e07-moving-content-2026-12-29/gesture')){
  source['../../../../crates/spinon-ffi/src/runtime_gpu/tap_history.rs']=
    '583d4f7fe6dc09dffe4213a58048c107b1f5000d70b64c74fea0b95c57712578';
}
// 이전 수집에는 보류 입력의 별도 헤더가 없었다.
if(early||localPage||archived('e07-ios-burst-2026-12-29/gesture')||archived('e07-moving-content-2026-12-29/gesture')){
  // 이 자료는 개발용 제출 기록을 추가하기 전에 얻었다.
  source['../../native/android.cc']='180a8ce1d48e8f55c755c45b2d4f504bfc6c7c61e84dd934a0cc31fe9e1f9fdf';
  source['../../native/app.h']='163d47bc4ac96a0a416de8b7eb6975674831206f8dc6172897ea004304066f02';
}
if(!previous&&!early&&!localPage){
  const header='../../native/ios_taps.h';
  source[header]=digest(readFileSync(new URL(header,import.meta.url)));
  if(archived('e07-ios-burst-2026-12-29/gesture')||archived('e07-moving-content-2026-12-29/gesture')){
    source['../../native/SpinonActivity.java']='09c72e2808d0e475779bd34b1557169bfe6a4a59bd75aa4364204fbf91f49af7';
    // 시뮬레이터에서 탭 통계를 수집하기 전의 두 기록이다.
    source['../../native/ios.mm']='48bb7e67ab9baef7718c921d4e317038881aa48f1704f42a39009e68a28a7329';
    source[header]='758088497a74c0a118142268c29df22f55e0349c902b33860c28dd2c44180d3d';
  }else{
    const queue='../../native/SpinonPendingTaps.java';
    source[queue]=digest(readFileSync(new URL(queue,import.meta.url)));
  }
}
const read=name=>readFileSync(join(dir,name));
const json=name=>JSON.parse(read(name));
const png=name=>assert.equal(read(name+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
const platforms=['android','ios'];
const taps=['start','pan','replace','fresh','removed'];
const web=['pan','two','first','during','ready','fresh','removed'];
if(mode!=='--verify'){
  assert.ok(base&&chrome&&['vite','rspack'].includes(mode));
  mkdirSync(dir,{mode:0o700});
  writeFileSync(join(dir,'source.json'),JSON.stringify(source,null,2)+'\n');
  const copy=(file,name)=>copyFileSync(file,join(dir,name));
  for(const p of platforms){
    const item=base+'-'+p+'/';
    for(const name of ['steps.json','build.json',...taps.map(n=>n+'.png')])copy(item+name,p+'-'+name);
  }
  copy(base+'-multi/results/observation.txt','android.txt');
  copy(base+'-two/observation.txt','ios.txt');
  for(const name of ['web.json',...web.map(n=>n+'.png')])copy(chrome+'-web/'+name,name);
}
assert.deepEqual(json('source.json'),source);
const {product,bundler,records,files}=json('web.json');
assert.equal(product,'Chrome/159.0.8154.113');
assert.ok(['vite','rspack'].includes(bundler));
assert.equal(bundler,mode==='--verify'?dir.split('/').at(-1):mode);
function validateFiles(files,platform){
  assert.deepEqual(files.map(f=>f.name).sort(),['app.js','app.js.map',platform==='web'?'index.html':'shell.html']);
  for(const file of files)assert.match(file.sha256,/^[0-9a-f]{64}$/);
}
validateFiles(files,'web');
for(const p of platforms){
  const build=json(p+'-build.json');
  assert.equal(build.device.version,p==='ios'?'iOS 26.2':'17');
  assert.equal(build.bundler,bundler);
  assert.equal(build.platform,p);
  assert.match(build.binary,/^[0-9a-f]{64}$/);
  validateFiles(build.files,p);
  const steps=json(p+'-steps.json');
  assert.deepEqual(steps.map(s=>s.action),taps);
  assert.ok(steps[0].frame.width>0&&steps[0].frame.height>0);
  for(const [i,s] of steps.entries()){
    assert.deepEqual(s.frame,steps[0].frame);
    assert.equal(s.label,i<2?'호출 0 0 0':i===2?'호출 1 0 0':'호출 1 0 1');
    assert.equal(s.target,i<2?'대상 0':'대상 81');
    assert.equal(s.button,i<2?'처음':'최종');
    png(p+'-'+s.action);
  }
}
assert.equal(read('android.txt').toString().trim(),
  'INSTRUMENTATION_RESULT: observation=시작=0 0+ 2+ 3+ 2- 1- 이동취소=0 0+ 3+ 1- 직접취소=0 0+ 261+ 262+ 1+ 1- 다중접촉=0\nINSTRUMENTATION_CODE: 0');
assert.equal(read('ios.txt').toString().trim(),'SPINON_TOUCH 처음 다중접촉=0\nSPINON_TOUCH 최종 정상=1');
assert.deepEqual(records.map(s=>s.action),web);
const regular=['touchstart','touchend','click'];
for(const [i,{action,events,lines}] of records.entries()){
  png(action);
  assert.equal(lines[0],'터치 확인');
  assert.equal(lines[1],['호출 0 0 0','호출 1 0 0','호출 1 1 0','호출 1 1 1'][i<2?0:i===2?1:i<5?2:3]);
  assert.equal(lines[3],i<2?'처음':i<4?'교체':'최종');
  assert.ok(events.every(e=>e[1]===true));
  assert.deepEqual(events.map(e=>e[0]),[
    ['touchstart','touchmove','touchcancel'],['touchstart','touchstart','touchend','touchend'],
    regular,['touchstart','click'],[],regular,regular][i]);
  if(i===1)assert.deepEqual(events.map(e=>e[2]),[1,2,1,0]);
  if(i===3){
    const [from,to]=events.map(e=>Number(e[4].split(' ')[1]));
    assert.ok(from>0&&to>from&&to<81);
  }
  if(i>3)assert.equal(lines[2],'대상 81');
}
console.log(bundler,'모바일 10단계, Android 취소, 두 모바일 다중 접촉, Chrome 7단계 확인');
