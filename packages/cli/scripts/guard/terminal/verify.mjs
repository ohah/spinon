import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../../src/graph-files.mjs';
import {build,matrix} from './build.mjs';
import {buttonHash,rebuildTerminal} from '../links/archive.mjs';

const [root]=process.argv.slice(2);
assert.ok(root);
const load=file=>JSON.parse(readFileSync(join(root,file),'utf8'));
// 묶음 전체에 같은 빌더를 적용한다. 새로 수집한 자료는 현재 소스로 검증한다.
const rebuild=load('vite-react-default.json').handler===buttonHash?rebuildTerminal:build;
const files=['sources.json'];
const sources=load('sources.json');
assert.deepEqual(sources,Object.fromEntries(['capture.mjs','build.mjs','archive.mjs','original.mjs',
  '../../../../../tools/css-reference/chromium-session.mjs'].map(name=>
  [name,digest(readFileSync(new URL(name,import.meta.url)))])));

// Chrome 159의 한 문서에서 실제로 관찰한 번호와 순서다. 클릭의 isPrimary도 따로 검사한다.
function expectedLive(mode){
  const browser=mode==='browser';
  const rejected='DevTools Input.dispatchTouchEvent: Must send a TouchStart first to start a new touch.';
  const event=(type,id,label='A')=>[type,true,'touch',id,id!==4&&type!=='click',label];
  const down=(id,label)=>event('pointerdown',id,label);
  const up=(id,label)=>event('pointerup',id,label);
  const tap=(id,label)=>[down(id,label),up(id,label),event('click',id,label)];
  const row=(action,count,events,hit='A',rejection=null)=>({action,count:String(count),events,hit,rejection});
  return {box:[101,100,200,100,402,874,1],rows:[
    row('cancel',0,[down(2),event('pointercancel',2)]),
    row('moveAfterCancel',0,[],'A',rejected),
    row('endAfterCancel',0,[],'A',rejected),
    row('two',0,[down(3),down(4),up(3),up(4)]),
    row('tap',1,tap(5)),
    row('duplicateEnd',1,[],'A',rejected),
    row('fresh',2,tap(6)),
    row('held',2,[down(7)],'B'),
    row('retarget',browser?3:2,browser?[up(7),event('click',7,'B')]:[up(7)],'B'),
    row('next',browser?4:3,tap(8,'B'),'B')
  ]};
}

// 시험용 객체를 주입한 콜백 검사다. Chrome이 스스로 보낸 이벤트와 섞지 않는다.
function expectedControls(mode){
  if(mode==='browser')return null;
  const stop=['prevent','stop'];
  const closed=mode==='original'?[]:stop;
  return [
    ['canceled',7,'A',closed],['late',7,'A',closed],
    ['accepted',7,'A',[]],['duplicate',7,'A',closed],
    ['other',7,'B',stop],['otherAgain',7,'B',closed],
    ['second',8,'B',closed],['primary',7,'A',stop],['reused',7,'A',[]]
  ];
}

for(const row of matrix){
  const {mode,bundler,framework}=row;
  const name=[bundler,framework,mode].join('-')+'.json';
  files.push(name);
  const expected={...await rebuild(row),product:'Chrome/159.0.8154.113',
    browserHash:'e0c92936cb30387f11e6e008f8b488c32fdc806ca8b322ad3860b0c6eec2c468',
    live:expectedLive(mode),injected:expectedControls(mode)};
  assert.deepEqual(load(name),expected);
}
assert.deepEqual(readdirSync(root).filter(name=>name!=='README.md').sort(),files.sort());
console.log('웹 문서 앱 10개 재빌드와 Chrome 100단계, 별도 콜백 입력 72건 일치');
