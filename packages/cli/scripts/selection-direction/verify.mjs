// 비교 앱의 즉시 조회, 다음 차례의 조회, 두 알림의 개수와 최종 교체를 각각 검사한다.
import assert from 'node:assert/strict';
import {inputEvidence} from '../editor-input/evidence.mjs';
import {sources} from './source.mjs';

const {build,capture,bundles,complete}=inputEvidence(sources,import.meta.url,'direction');
const dex=new Set();
const backward='13f 13f 13b 13b 13n 22b 13b';
const forward='13f 13f 13b 13b 13n 22f 13b';
function verify(framework,bundler,platform,before=false){
  const key=(before?'before-':'')+[framework,bundler,platform].join('-');
  const editor=build(key,framework,bundler,platform);
  const web=platform==='web',android=platform==='android';
  if(android){
    if(before)assert.ok(!dex.has(editor));
    else dex.add(editor);
  }
  for(const [index,step] of ['blurred','focused','replace'].entries()){
    const focus=index>0,replaced=index===2;
    const value=['abcde','a💙bc','a7bc'][index];
    const request=focus&&!before?forward:backward;
    const later=before?(android?'13n 13f 13b 13b 13n 22n 13b':'13n 13n 13n 13n 13n 22n 13n'):request;
    const counts=before?(android?'22 11 11 00 11 12 11':'22 22 22 22 00 12 22'):'11 00 11 00 11 11 11';
    const labels=['Direction','Code','Request '+(replaced?'-':request),'Later '+(replaced?'22n':later),
      'Events '+(replaced?'-':counts),'State '+index+' '+value];
    const row=capture(key+'/'+step,platform,labels,value,focus);
    const selection=replaced?[2,2,'none',true]:[1,3,'backward',focus];
    assert.deepEqual(row.selection,web?selection:undefined,key+'/'+step);
  }
}

for(const framework of ['react','vue','svelte'])for(const bundler of ['vite','rspack']){
  for(const platform of ['web','android','ios'])verify(framework,bundler,platform);
}
assert.equal(dex.size,1);
for(const platform of ['android','ios'])verify('react','vite',platform,true);
assert.deepEqual(bundles.get('beforereact-vite'),bundles.get('app-react-vite'));
const screens=complete(14,60);
console.log('선택 방향 · 웹과 모바일 18개, 변경 전 두 앱, 화면 '+screens+'개 확인');
