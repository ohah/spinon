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
// 354fd879e의 선택·조합 기록과 전송 순번 실험만 당시 편집기의 지문을 사용한다.
const editable=Object.freeze({
  android:'1b3d245447f2788b4ddc1283b3c06e06f8daedd23fea50b22f18b528ec5ffee9',
  ios:'c7f1bb4bba36bdcc298b73e20b2772bb7580005e4b3da9358a451f9f8d9109e2',
});
// caca78c09의 원본과 검사에서 명시한 보관 사본만 당시 호스트로 대조한다.
export const beforeRange=join(evidence,'u06-readonly-2026-12-30');
const previousInput=Object.freeze({
  android:'d385815f87d07eb8d81154177a2785f771f1b36267e34edc8b9983e2f2bcd013',
  ios:'ec422a17ade10158ff4fad54f42e63842a5c59ea2216bdba7d2214a2990da724',
});
export function readOnlyInputs(root,platform,live){
  if(resolve(root)!==beforeRange)return live;
  return {...live,host:previousInput[platform],
    renderer:'cdfc9632fc7fb80272934022f128cdf5e88fdd67b9a0b986a55dfc33e755e28b',
    dispatch:'771fd29c0a2a1d1286807aad8201fa347041b6c7b47d01130d5faf17b9d124f4',
    controls:'d539fd304686e8402823bfad066d23614897887b45a3a83210731f278a087c70'};
}
export function readOnlyEditor(root,platform,live,composition){
  if(resolve(root)!==(composition?join(beforeRange,'composition'):beforeRange))return live;
  const fixture=composition?{
    android:'e74fbbdb9d86c23bafedc6bae0ebc857d7398978f5d6bed56fc3084fa610f9ef',
    ios:'5a658439ea1c7fc589f05f23927f1c2d6d94ea945c2a8b9030d8b19e154e2252',
  }:{
    android:'6b25819602b88987b2de0c1f9a90f3fcea251562e3dcf3adc935a6628ca51b29',
    ios:'0efd65068f4856d9fd030360f7128702e99df12faafd974718c4ab750fe13277',
  };
  return {source:previousInput[platform],driver:live.driver,fixture:fixture[platform]};
}
export function recordedEditor(root,platform,now,selection,recordedCopy=false){
  if(!selection&&resolve(root)===join(beforeRange,'composition'))return readOnlyEditor(root,platform,now,true);
  const target=join(evidence,'u06-selection-2026-12-29',selection?'':'composition');
  if(!recordedCopy&&resolve(root)!==target)return now;
  const fixture=selection?{
    android:'6d8cf33066d6b4e84b431803e86663cd5c598e18a58b481ce688822e29a41f9b',
    ios:'04c1fb9cfa54d308e5fc51ba92711f381a73d78d2e7c726561e32d814bba9455',
  }:{
    android:'9f1df549ff7440c4e04f30022594dce6ca09710f0a05421b427c84c74d79168a',
    ios:'9e8466a6f7cb3b4384e74ae83ceaf63d3d0f9c4ca0db12b7f1f55fb00489212e',
  };
  return {source:editable[platform],driver:now.driver,fixture:fixture[platform]};
}
// a68123754의 선택 요청 자료다. 새로 수집한 결과는 같은 이름이어도 현재 소스와 비교한다.
export const beforeRead=join(evidence,'u06-input-range-2026-12-30');
export function rangeEditor(root,platform,live){
  if(resolve(root)!==beforeRead||!['android','ios'].includes(platform))return live;
  const [source,fixture]=platform==='android'?
    ['aae81abbd3675981e37a4105a6ccf0de302b47a40ea58dbe47e73aa99ca779ce',
     'c87bbd72f0e095cefb04faa9a616703831c3c4c2d7adca170452b77c60b306ba']:
    ['f5aeb327c01bd32199ec6646db04e1ca9cc93ece0c10d253803eaeed02762053',
     '261c4a0d451467db3c5cf8643148a036590278e2ec6b924b9d6f21262cd60f6d'];
  return {source,fixture,driver:live.driver};
}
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
// 83876390d의 이동 시험에서 함께 실행한 취소와 드래그만 당시의 소스로 대조한다.
const motion='s08-android-batched-motion-2026-12-31';
export const motionArchive=join(evidence,motion);
const pending='s08-ios-pending-taps-2026-12-31';
export const pendingArchive=join(evidence,pending);
export const attachArchive=join(evidence,'s11-android-attach-2026-12-31');
// 817afafbf부터 3990ad62b까지 Android 표면 연결과 이미지 크기를 수집한 공통 도구다.
export const previousCollector='da7abdfd57034a923aa9560db4a2922ad53fdf1177143de776f781a43b1b849a';
// 3e3c70469의 표면 연결과 b93dde653의 보류 탭 기록이다.
add('android','27de8835cd8187136b35c7cf56272355f23504e6b1d2d1f8cb7f5c6b809341bb','s11-android-attach-2026-12-31');
const tapControls=new Map([[motionArchive,'android'],[pendingArchive,'ios']]);
for(const bundler of ['vite','rspack']){
  for(const profile of ['queue','cancel','original-pan','original-cancel','repeat-pan']){
    if(profile==='repeat-pan'&&bundler!=='rspack')continue;
    add('ios','28fd215b10acbf74a0604eabb4416a092368d6b86fd7355bbd021535ffd03a6d',pending,bundler,profile);
    tapControls.set(join(pendingArchive,bundler,profile),'ios');
  }
  for(const profile of ['path','queue','cancel','pan']){
    tapControls.set(join(motionArchive,bundler,profile),'android');
    add('android','1beb46a8ea593072d6fce79cbaed88c09e2097ccf56cffc3a3fd23831ceed4b0',motion,bundler,profile);
  }
}
const transitions='s08-android-accessibility-transitions-2026-12-29';
add('android',android,transitions);
const reasons='e05-tap-reasons-2026-12-29';
const controls=new Map([[join(evidence,reasons,'diagnostic','tree'),'android']]);
// ec41fba63까지의 모바일 컨트롤 지문이다. 다른 경로와 플랫폼은 현재 지문으로 대조한다.
// 편집 위치를 함께 보내기 전의 앱 헤더는 컨트롤과 같은 기록에서만 사용한다.
export function recordedApp(folder,platform,live){
  return controls.get(resolve(folder))===platform
    ? '9d35da15cedf7db25c143f52528654b6dc1ad7e8f22e461d7b4f4d0a77ae7006' : live;
}
// 7532a4f7b까지 터치와 접근성 실행을 구분하기 전의 탭 진입점이다.
// 컨트롤과 함께 확인한 원본의 경로와 플랫폼에만 당시 지문을 적용한다.
export function recordedTapProbe(folder,platform,live){
  return controls.get(resolve(folder))===platform
    ? 'f54982641181c03255e795499ac3532d9e0844725baafc8b4db69c4a0fd48f62' : live;
}
export function recordedControls(folder,platform,live){
  // 두 시험에서 전후 앱 모두 9de611603의 컨트롤을 사용했다.
  if(tapControls.get(resolve(folder))===platform){
    return 'ee5f53d99cac215046f4ae296a6b583e3d70e52462c2769b1c8551d658edd5da';
  }
  return controls.get(resolve(folder))===platform
    ? '4d33f72fa54d0e2a0e68d0c6bc9298656b187a9bd73ce730bf08ea7d268b6fe3' : live;
}
// 2454934bf까지의 탭 기록이다. 전환 중인 버튼을 받기 전에 얻은 자료만 당시 지문으로 대조한다.
export function recordedTapHistory(folder,platform,live){
  const path=resolve(folder);
  return tapControls.get(path)===platform||controls.get(path)===platform
    ? 'af14c6347e4ec9967930f79f6227004434d996273917bd62d904fecf3afe2098' : live;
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
      add(platform,editable[platform],'e05-tap-window-2026-12-30',platform,profile+'-'+bundler);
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
