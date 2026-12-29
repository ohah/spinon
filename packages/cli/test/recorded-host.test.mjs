import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
import {join} from 'node:path';
import test from 'node:test';
import {recordedFrameSources,recordedHost} from '../scripts/burst/recorded-host.mjs';

const base=fileURLToPath(new URL('../../../spec/internal/evidence/',import.meta.url));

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
