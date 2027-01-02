import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {recordInputs,verifyMatrix} from '../scripts/html-results.mjs';
import {fileURLToPath} from 'node:url';
import {join} from 'node:path';
import test from 'node:test';
import {rangeEditor,readOnlyEditor,readOnlyInputs,recordedApp,recordedControls,recordedFrameSources,recordedHost,recordedTapHistory,recordedTapProbe} from '../scripts/burst/recorded-host.mjs';

const base=fileURLToPath(new URL('../../../spec/internal/evidence/',import.meta.url));

test('길이 제한 전의 세 기록만 당시 플랫폼의 호스트와 컨트롤을 참조한다',()=>{
  const motion=join(base,'s08-android-batched-motion-2026-12-31');
  const pending=join(base,'s08-ios-pending-taps-2026-12-31');
  const attach=join(base,'s11-android-attach-2026-12-31');
  const historical=recordedControls(motion,'android','current');
  assert.match(historical,/^[a-f0-9]{64}$/);
  for(const [folder,platform] of [[motion,'android'],[pending,'ios'],
    [join(motion,'rspack','pan'),'android'],[join(pending,'vite','original-cancel'),'ios']]){
    assert.equal(recordedControls(folder,platform,'current'),historical);
    assert.equal(recordedControls(folder,platform==='ios'?'android':'ios','current'),'current');
    assert.equal(recordedControls(folder+'-copy',platform,'current'),'current');
  }
  for(const [folder,platform] of [[attach,'android'],[join(pending,'rspack','repeat-pan'),'ios']]){
    assert.match(recordedHost(folder,platform,'current'),/^[a-f0-9]{64}$/);
    assert.equal(recordedHost(folder,platform==='ios'?'android':'ios','current'),'current');
    assert.equal(recordedHost(folder+'-copy',platform,'current'),'current');
  }
  assert.equal(recordedHost(join(pending,'vite','repeat-pan'),'ios','current'),'current');
  assert.equal(recordedControls(attach,'android','current'),'current');
});

test('선택 조회 전의 편집기와 앱 헤더는 원래 기록과 플랫폼에만 적용한다',()=>{
  const root=join(base,'u06-input-range-2026-12-30');
  const live={source:'live',driver:'same',fixture:'live'};
  const hashes=new Set();
  for(const p of ['android','ios']){
    const archived=rangeEditor(root,p,live);
    assert.equal(archived.driver,live.driver);
    assert.match(archived.source,/^[a-f0-9]{64}$/);
    assert.match(archived.fixture,/^[a-f0-9]{64}$/);
    hashes.add(archived.source);
    hashes.add(archived.fixture);
    assert.equal(rangeEditor(root+'-copy',p,live),live);
    assert.equal(rangeEditor(join(root,'other'),p,live),live);
    const folder=join(base,'e05-tap-window-2026-12-30',p,'retained-vite');
    assert.match(recordedApp(folder,p,'now'),/^[a-f0-9]{64}$/);
    assert.equal(recordedApp(folder,p==='ios'?'android':'ios','now'),'now');
    assert.equal(recordedApp(folder+'-copy',p,'now'),'now');
  }
  assert.equal(rangeEditor(root,'web',live),live);
  assert.equal(hashes.size,4);
});

test('읽기 전용 구현 당시의 파일은 그 기록에서만 대조한다',()=>{
  const root=join(base,'u06-readonly-2026-12-30');
  const comp=join(root,'composition');
  const live={source:'now',fixture:'now',driver:'same',controls:'live',host:'live'};
  for(const p of ['android','ios']){
    const editor=readOnlyEditor(root,p,live,false);
    const inputs=readOnlyInputs(root,p,live);
    assert.match(editor.source,/^[0-9a-f]{64}$/);
    assert.equal(editor.source,inputs.host);
    assert.match(inputs.controls,/^[0-9a-f]{64}$/);
    assert.match(inputs.dispatch,/^[0-9a-f]{64}$/);
    assert.match(inputs.renderer,/^[0-9a-f]{64}$/);
    assert.equal(editor.driver,live.driver);
    assert.notEqual(editor.fixture,readOnlyEditor(comp,p,live,true).fixture);
    assert.equal(readOnlyInputs(root+'-copy',p,live),live);
    assert.equal(readOnlyEditor(comp,p,live,false),live);
    assert.equal(readOnlyEditor(root,p,live,true),live);
    assert.equal(readOnlyEditor(comp+'-copy',p,live,true),live);
  }
});

test('지정한 기록과 플랫폼이 모두 맞을 때만 당시의 호스트 지문을 쓴다',()=>{
  const first=join(base,'e05-android-tap-counters-2026-12-29/weighted-vite');
  const later=join(base,'s08-android-cancel-2026-12-29/repeat/vite');
  const ios=join(base,'s08-ios-cancel-2026-12-29/rspack');
  const live='current-source';
  const pins=[recordedHost(first,'android',live),recordedHost(later,'android',live),recordedHost(ios,'ios',live)];
  for(const pin of pins)assert.match(pin,/^[0-9a-f]{64}$/);
  assert.equal(new Set(pins).size,3);
  for(const [path,platform] of [[first,'ios'],[later,'ios'],[ios,'android'],
    [later+'-copy','android'],[join(first,'next'),'android'],
    [join(base,'copy','s08-ios-cancel-2026-12-29/rspack'),'ios'],
    [join(base,'s08-android-cancel-2026-12-29/initial/vite'),'android']]){
    assert.equal(recordedHost(path,platform,live),live);
  }
});

test('선택 변경 전의 기각 사유는 당시 호스트와 네 칸 행을 함께 사용한다',()=>{
  const reasons=join(base,'e05-tap-reasons-2026-12-29');
  const live='current-source';
  for(const platform of ['android','ios']){
    const capture=join(reasons,platform,'rename-vite');
    const pin=recordedHost(capture,platform,live);
    assert.match(pin,/^[0-9a-f]{64}$/);
    assert.equal(recordedHost(join(reasons,platform,'resize-rspack'),platform,live),pin);
    assert.equal(recordedHost(capture,platform==='ios'?'android':'ios',live),live);
    assert.equal(recordedHost(capture+'-copy',platform,live),live);
    assert.equal(recordedHost(join(reasons,platform,'pan-vite'),platform,live),live);
    assert.equal(recordedHost(join(reasons,'diagnostic/tree'),platform,live),platform==='android'?pin:live);
    assert.equal(recordedFrameSources(capture,platform),null);
  }
});

test('전환 중인 버튼을 받기 전의 탭 기록은 지정한 자료와 플랫폼에만 쓴다',()=>{
  const live='현재';
  const pins=new Set();
  for(const [path,platform] of [
    ['s08-android-batched-motion-2026-12-31','android'],
    ['s08-android-batched-motion-2026-12-31/vite/pan','android'],
    ['s08-ios-pending-taps-2026-12-31/rspack/repeat-pan','ios'],
    ['e05-tap-reasons-2026-12-29/ios/rename-vite','ios'],
    ['e05-tap-window-2026-12-30/android/moved-rspack','android'],
  ]){
    const folder=join(base,path);
    const pin=recordedTapHistory(folder,platform,live);
    assert.match(pin,/^[a-f0-9]{64}$/);
    pins.add(pin);
    assert.equal(recordedTapHistory(folder,platform==='ios'?'android':'ios',live),live);
    assert.equal(recordedTapHistory(folder+'-copy',platform,live),live);
  }
  assert.equal(pins.size,1);
  const run=JSON.parse(readFileSync(join(base,'e05-tap-window-2026-12-30/android/moved-rspack/run.json')));
  assert.ok(pins.has(run.hostSources['tap_history.rs']));
  // 전환의 근거와 이전 접촉 기록은 이 지문을 빌리지 않는다.
  for(const path of ['c24-transitions-2027-01-02','e07-moving-content-2026-12-29/gesture/vite']){
    assert.equal(recordedTapHistory(join(base,path),'android',live),live);
  }
});

test('문서 참조 이전 컨트롤은 보관된 기각 사유와 창 기록에만 쓴다',()=>{
  const live='현재';
  for(const platform of ['android','ios']){
    const window=join(base,'e05-tap-window-2026-12-30',platform);
    const capture=join(window,'retained-vite');
    const probe=recordedTapProbe(capture,platform,live);
    assert.equal(probe,JSON.parse(readFileSync(join(capture,'run.json'))).hostSources['tap_probe.rs']);
    assert.equal(recordedTapProbe(join(base,'e05-tap-reasons-2026-12-29',platform,'rename-rspack'),platform,live),probe);
    assert.equal(recordedTapProbe(capture,platform==='ios'?'android':'ios',live),live);
    const original=recordedControls(capture,platform,live);
    assert.match(original,/^[a-f0-9]{64}$/);
    assert.equal(recordedControls(join(base,'e05-tap-reasons-2026-12-29',platform,'rename-rspack'),platform,live),original);
    assert.equal(recordedControls(capture,platform==='ios'?'android':'ios',live),live);
    for(const path of [capture+'-copy',join(window,'rename-vite'),join(window,'copy','retained-vite')]){
      assert.equal(recordedControls(path,platform,live),live);
      assert.equal(recordedTapProbe(path,platform,live),live);
    }
  }
});

test('이미지 크기를 수집한 당시의 도구는 종합 기록 전체가 같을 때만 쓴다',()=>{
  const path=join(base,'r01-image-dimensions-2026-12-31','record');
  const matrix=readFileSync(join(path,'matrix.json'));
  const key='../../scripts/record-host.mjs';
  const recorded=verifyMatrix(path,undefined,matrix);
  assert.notEqual(recorded.hashes[key],recordInputs(undefined,'vite')[key]);
  assert.throws(()=>verifyMatrix(path,undefined,Buffer.concat([matrix,Buffer.from(' ')])),assert.AssertionError);
  assert.throws(()=>verifyMatrix(path),assert.AssertionError);
});

test('종합 기록 전체가 달라지면 과거 어댑터 지문을 허용하지 않는다',()=>{
  const group=join(base,'j18-frameworks-2026-12-28','vite');
  const original=readFileSync(join(group,'matrix.json'));
  const changed=Buffer.concat([original,Buffer.from(' ')]);
  for(const framework of ['vue','svelte']){
    const path=join(group,framework);
    const recorded=verifyMatrix(path,framework,original);
    const renderer='../../../renderer/src/document.mjs';
    assert.notEqual(recorded.hashes[renderer],recordInputs(framework,'vite')[renderer]);
    assert.throws(()=>verifyMatrix(path,framework,changed),assert.AssertionError);
    assert.throws(()=>verifyMatrix(path,framework),assert.AssertionError);
  }
});

test('세 칸 기각 기록은 지정한 원본 경로와 플랫폼에만 적용한다',()=>{
  const original=join(base,'s08-replaced-frame-2026-12-29/android/replace-vite');
  const pinned=recordedFrameSources(original,'android');
  assert.deepEqual(Object.keys(pinned),['app.h','tap_frames.h']);
  for(const pin of Object.values(pinned))assert.match(pin,/^[0-9a-f]{64}$/);
  assert.equal(recordedFrameSources(original,'ios'),null);
  for(const path of [original+'-copy',join(original,'child'),
    join(base,'s08-replaced-frame-2026-12-29/android/resize-vite'),
    join(base,'e05-tap-reasons-2026-12-29/android/replace-vite'),
    join(base,'e05-android-tap-counters-2026-12-29/weighted-vite')]){
    assert.equal(recordedFrameSources(path,'android'),null);
  }
});
