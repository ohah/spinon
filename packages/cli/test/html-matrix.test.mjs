import assert from 'node:assert/strict';
import test from 'node:test';
import { combinations,verifyObservation } from '../scripts/html-results.mjs';

const saved=['saved','저장 1회','73',false,true];

test('첫 HTML 비교 대상은 번들러별 웹·두 모바일 조합을 빠짐없이 포함한다',()=>{
  assert.deepEqual(combinations.map(pair=>pair.join('/')).sort(),[
    'android/rspack','android/vite','ios/rspack','ios/vite','web/rspack','web/vite',
  ]);
});

test('모바일 문단 내용이 맞더라도 링크 역할, 목록, 입력값과 비활성 상태를 확인한다',()=>{
  const nodes=[
    ['TextView','출석 기록'],['TextView','저장 1회'],['EditText','번호','73'],
    ['Button','저장','',false],['ImageView','스피논'],['TextView','다시 쓰기','다시 쓰기'],
    ['ListView',''],['TextView','참가자 73'],
  ].map(([type,label,value='',enabled=true])=>({role:'android.widget.'+type,label,value,enabled}));
  verifyObservation('android',nodes,saved);
  for (const edit of [
    items=>{items[2].value='37';},
    items=>{items[3].enabled=true;},
    items=>{items[5].role='android.widget.Button';},
    items=>{items.splice(6,1);},
    items=>{items.push(items[7]);},
  ]) {
    const copy=structuredClone(nodes);
    edit(copy);
    assert.throws(()=>verifyObservation('android',copy,saved),assert.AssertionError);
  }
});

test('iOS는 목록 그룹과 그 중앙에서 읽은 행을 각각 확인한다',()=>{
  const tree=[
    ['AXStaticText','출석 기록'],['AXStaticText','저장 1회'],['AXTextField','번호','73'],
    ['AXButton','저장',null,false],['AXImage','스피논'],['AXLink','다시 쓰기'],
  ].map(([role,label,value=null,enabled=true])=>({role,label,value,enabled}));
  const group={role:'AXGroup',roleDescription:'list',rowAtCenter:{role:'AXStaticText',label:'참가자 73'}};
  tree.push(group);
  verifyObservation('ios',tree,saved);
  group.rowAtCenter.label='참가자 37';
  assert.throws(()=>verifyObservation('ios',tree,saved),assert.AssertionError);
  group.rowAtCenter.label='참가자 73';
  group.roleDescription='group';
  assert.throws(()=>verifyObservation('ios',tree,saved),assert.AssertionError);
});
