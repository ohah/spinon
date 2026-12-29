// 수집 당시 호스트와 현재 호스트를 구분한다. 저장소의 지정된 기록 외에는 현재 소스를 검사한다.
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const evidence=fileURLToPath(new URL('../../../../spec/internal/evidence/',import.meta.url));
// 7623dbb7e 직전 Android와 68e0ffd2f의 Android 및 iOS 호스트를 각각 대조했다.
const originalAndroid='500d68f3de6faba2e1ca3bc16baf809bd1630dd975e40a1a6a9330e635db6af0';
const android='98dfc15a374fe64200d91235876dfc41a8a3b376072358307910f97dc3574931';
const ios='086b381fe4235b1fb495c0633b84495cb0ad0bd7bf7d2d33f80ecd74d7fdeaa8';
// 6201d7340까지 두 호스트가 사용한 선택 처리다. 기각 사유가 있는 네 칸 행을 유지한다.
export const beforeSelection=Object.freeze({
  android:'1b6c2f0c511adcb945dd72b103298c03b781855fd03700ffabf4637411d3081d',
  ios:'83b3736914edc5106f80953ede091848a0e9442684cb008e5f393dc292ac4e2b',
});
const records=new Map();
const oldFrames=new Map();
function frame(platform,hash,...path){
  add(platform,hash,...path);
  oldFrames.set(join(evidence,...path),platform);
}

// 세 칸짜리 기각 행은 21e3f7066 이전에 수집한 아래 고정 경로에서만 사용한다.
export function recordedFrameSources(folder,platform){
  if(oldFrames.get(resolve(folder))!==platform)return null;
  return {
    'app.h':'45188b46ee7a3cd2f3d3528072d23da5cd8dcd2c91c7bd7f5ef23efc7ff7e19d',
    'tap_frames.h':'4cb95336a65b270eaa875b95e42aea6293a2287673962284b50e407e23785976',
  };
}
function add(platform,hash,...path){
  records.set(join(evidence,...path),{platform,hash});
}
const transitions='s08-android-accessibility-transitions-2026-12-29';
add('android',android,transitions);
const reasons='e05-tap-reasons-2026-12-29';
const controls=new Map([[join(evidence,reasons,'diagnostic','tree'),'android']]);
// ec41fba63까지의 모바일 컨트롤 지문이다. 다른 경로와 플랫폼은 현재 지문으로 대조한다.
export function recordedControls(folder,platform,live){
  return controls.get(resolve(folder))===platform
    ? '4d33f72fa54d0e2a0e68d0c6bc9298656b187a9bd73ce730bf08ea7d268b6fe3' : live;
}
add('android',beforeSelection.android,reasons,'diagnostic','tree');
for(const platform of ['android','ios']){
  const current=platform==='ios'?ios:android;
  const previous=platform==='ios'?ios:originalAndroid;
  const frames='s08-tap-frames-2026-12-29';
  const cancel='s08-'+platform+'-cancel-2026-12-29';
  add(platform,previous,frames,'off',platform);
  for(const bundler of ['vite','rspack']){
    for(const profile of ['strict','weighted']){
      const key=profile+'-'+bundler;
      add(platform,previous,'e05-'+platform+'-tap-counters-2026-12-29',key);
      add(platform,previous,frames,platform,key);
    }
    for(const profile of ['replace','resize','rename']){
      add(platform,beforeSelection[platform],reasons,platform,profile+'-'+bundler);
      controls.set(join(evidence,reasons,platform,profile+'-'+bundler),platform);
    }
    for(const profile of ['retained','evicted','moved']){
      controls.set(join(evidence,'e05-tap-window-2026-12-30',platform,profile+'-'+bundler),platform);
    }
    for(const profile of ['replace','pan']){
      frame(platform,current,'s08-replaced-frame-2026-12-29',platform,profile+'-'+bundler);
    }
    frame(platform,current,cancel,bundler);
    if(platform==='android'){
      frame(platform,current,cancel,'repeat',bundler);
      frame(platform,current,transitions,'neighbors',bundler,'frames');
    }
  }
}

export function recordedHost(folder,platform,sourceHash){
  const record=records.get(resolve(folder));
  return record?.platform===platform?record.hash:sourceHash;
}
