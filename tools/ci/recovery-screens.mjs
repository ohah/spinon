// 상태와 접근성 자료가 같은 경우에도 표시한 앱의 문구와 위치를 대조한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../packages/cli/src/graph-files.mjs';
import {decodeRgbaPng} from '../css-reference/read-png-rgba.mjs';
import screens from './recovery-screens.json' with {type:'json'};

// D04 저장 한도 시험에서 처음 보관한 Vite Android 내장본의 파일 전체 지문이다.
const original={
  builtin:'5c7598b63db5c692ab448777cf725714c10936a73c40f672a15d35904334431f',
  'builtin-tap':'3c6193c4b5e7e4e0ad26b3abf5fb1e538ebc32bbc91c99daaafd44059af592eb',
};
const areas={
  android:{width:1080,height:2400,top:148,bottom:594},
  ios:{width:1206,height:2622,top:221,bottom:703},
};
const phases=new Map();
for(const [image,steps] of [
  ['builtin',['builtin','over','empty','damaged','corrupt']],
  ['signed',['signed','restart','forged','replay','throw','timeout','recover']],
  ['pending',['pending']],
  ['next',['next']],
]){
  for(const name of steps){
    phases.set(name,image);
    if(name!=='pending')phases.set(name+'-tap',image+'-tap');
  }
}

export function recoveryPixels(bytes,platform){
  const area=areas[platform];
  const {width,height,rgba}=decodeRgbaPng(bytes);
  assert.deepEqual([width,height],[area.width,area.height],'복구 화면 크기');
  return digest(rgba.subarray(area.top*width*4,area.bottom*width*4));
}

export function verifyScreens(path,profile,{bundler,platform,observations,device}){
  for(const {name,png} of observations){
    const phase=phases.get(name);
    assert.ok(phase,'알 수 없는 복구 단계');
    const bytes=readFileSync(join(path,name+'.png'));
    assert.equal(digest(bytes),png);
    // 이전 Vite Android 내장본 두 장만 당시의 밝은 화면으로 대조한다.
    const prior=device.app==='dev.spinon.preview.pf85ff59b596a5296'&&original[name]===png&&
      profile==='staging'&&bundler==='vite'&&
      platform==='android'&&Object.hasOwn(screens.archived,name);
    const expected=prior?screens.archived[name]:screens[platform][phase];
    assert.equal(recoveryPixels(bytes,platform),expected,
      '화면 불일치 '+[profile,bundler,platform,name].join('/'));
  }
}
