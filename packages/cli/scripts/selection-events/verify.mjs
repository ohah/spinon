// 선택 요청과 실제 편집기의 알림, 커서 이동 이후의 다음 입력을 별개로 확인한다.
import assert from 'node:assert/strict';
import {inputEvidence} from '../editor-input/evidence.mjs';
import {sources} from './source.mjs';
import {noticeSteps} from './steps.mjs';

const {build,capture,bundles,complete}=inputEvidence(sources,import.meta.url,'notice');
const dex=new Set();
function ordinary(framework,bundler,platform,before=false){
  const key=(before?'before-':'')+[framework,bundler,platform].join('-');
  const editor=build(key,framework,bundler,platform);
  if(platform==='android')dex.add(editor);
  const web=platform==='web';
  // 이 수집본에서의 상대 순서를 기록한다. 두 종류의 순서가 모든 브라우저에서 고정된다는 뜻은 아니다.
  const groups=before?'-.-.-.-.-.?!.-':web?'CS.-.CSS.CS.CS.SC.CS':'CS.-.CSS.CS.CS.CS.CS';
  const other=before?'-.-.-':web&&framework==='react'?'SC.-.SC':'CS.-.CS';
  for(const step of ['ready','focus','left','insert']){
    const insert=step==='insert';
    const value=insert?'a💙b1c':'a💙bc';
    const live=insert?(before?'I -':'CIC 5-5'):step==='left'&&!before?'C 4-4':'- -';
    const labels=['Notices','Code','Groups '+groups,'Other '+other,'Live '+live,'State '+value];
    capture(key+'/'+step,platform,labels,value,step!=='ready');
  }
}

for(const framework of ['react','vue','svelte'])for(const bundler of ['vite','rspack']){
  for(const platform of ['web','android','ios'])ordinary(framework,bundler,platform);
}
for(const platform of ['android','ios'])ordinary('react','vite',platform,true);
assert.equal(dex.size,1);
assert.deepEqual(bundles.get('beforereact-vite'),bundles.get('app-react-vite'));

const checks=[
  ['range',1,3,'CS',2],
  ['same',1,3,'CS',2],
  ['caret',3,3,'CSC',3],
  ['expand',0,4,'CSCCS',4],
  ['replace',1,1,'CSCCSIC',5],
];
assert.deepEqual(noticeSteps,checks.map(([step,start,end])=>
  step==='replace'?{step,insert:'Q'}:{step,range:[start,end]}));
for(const platform of ['android','ios']){
  const key='editor-'+platform,android=platform==='android';
  assert.ok(!dex.has(build(key,'react','vite',platform)));
  for(const [step,anchor,caret,events,revision] of checks){
    const value=step==='replace'?'Qc':'a💙bc';
    const labels=['Selection','Code','State '+value,'Seen '+events+' '+anchor+'-'+caret];
    const row=capture(key+'/'+step,platform,labels,value,!android);
    const expected={step,value,app:value,original:true,ready:true,revision,
      anchor,caret,focus:!android,action:0,type:android?1:0,start:-1,end:-1};
    assert.deepEqual(row.field,expected,key+'/'+step);
    // 편집기 위치와 앱의 표시 번호는 같은 차례에 도착하지 않을 수 있다. 첫 관찰도 따로 고정한다.
    const first=({range:1,caret:android?2:3,expand:3})[step]??revision;
    assert.deepEqual(row.sample,{...expected,revision:first},key+'/'+step+'/first');
  }
}
const screens=complete(16,90);
console.log('입력 선택 알림 · 일반 앱 18개, 이전 앱 2개, 편집기 2개, 화면 '+screens+'개 확인');
