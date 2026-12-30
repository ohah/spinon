// 문서 전파와 앱 처리기, OS의 실제 입력값과 활성 편집기를 분리해서 확인한다.
import assert from 'node:assert/strict';
import {inputEvidence} from '../editor-input/evidence.mjs';
import {sources} from './source.mjs';

const {build,capture,bundles,complete}=inputEvidence(sources,import.meta.url,'focus');
const dex=new Set();
const steps=[
  ['ready','-',0],
  ['first','A',2],
  ['same','A',2],
  ['edit','A',2],
  ['second','B',6],
  ['back','A',10],
  ['leave','-',12],
];
function verify(framework,bundler,platform,prefix=''){
  const key=prefix+[framework,bundler,platform].join('-');
  const editor=build(key,framework,bundler,platform);
  const web=platform==='web',android=platform==='android';
  if(android&&!prefix)dex.add(editor);
  const before=prefix==='before-';
  for(const [i,[step,active,n]] of steps.entries()){
    const edit=Number(i>=3),count=before?0:n;
    const events='FIBOfiboFIBO'.slice(0,count)||'-';
    const links=(prefix?'------------':'--BBAAAABB--').slice(0,count)||'-';
    const app='FBfbFB'.slice(0,count/2)||'-';
    const state=[before?'?':active,count,count/2,edit,before?1+edit:0].join(' ');
    const menu=platform==='ios'&&step==='same'?['Select','Select All','AutoFill']:[];
    const labels=['Focus','First','Second','Events '+events,'Links '+links,'App '+app,'State '+state,...menu];
    const row=capture(key+'/'+step,platform,labels,edit?'a7':'a',active==='A',[['b',active==='B']]);
    if(menu.length)assert.ok(row.tree.slice(-3).every(r=>r.role==='AXStaticText'));
    assert.equal(row.active,web?(active==='-'?'body':active.toLowerCase()):undefined);
  }
  return editor;
}
for(const framework of ['react','vue','svelte'])for(const bundler of ['vite','rspack']){
  for(const platform of ['web','android','ios'])verify(framework,bundler,platform);
}
assert.equal(dex.size,1);
for(const platform of ['android','ios']){
  const before=verify('react','vite',platform,'before-');
  const unpaired=verify('react','vite',platform,'unpaired-');
  if(platform==='android'){
    assert.equal(before,unpaired);
    assert.ok(!dex.has(unpaired));
  }
}
// 첫 구현에서 이동 상대를 잃은 문제는 편집기의 통지 순서만 바꿔 수정했다.
assert.notDeepEqual(bundles.get('beforereact-vite'),bundles.get('app-react-vite'));
const screens=complete(16,154);
console.log('한 줄 입력의 포커스 · 웹과 모바일 18개, 이전 앱 2개, 이동 상대 누락 앱 2개, 화면 '+screens+'개 확인');
