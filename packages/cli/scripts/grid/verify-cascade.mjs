import assert from 'node:assert/strict';
import {verifyLayout} from './verify-layout.mjs';

const tags='div p div div div div div button'.split(' ');
const displays=tags.map(()=>'block');
const active=i=>[1,2,4].includes(i);
const colors=i=>[
  [3,'34445d'],[4,active(i)?'a4e6dd':'e1d5fb',0.75],[5,active(i)?'126b5b':'6e49a8'],[6,'436bb2'],
  // 부모 중앙은 높이 32인 자식에 가린다. 높이 24일 때는 부모가 보인다.
  [4,active(i)?'126b5b':'e1d5fb'],
];
function layout(i) {
  const width=160+(active(i)?40:i===0?16:24);
  return [
    [0,0,320,264],[0,48,320,48],[0,96,320,80],[0,96,32,24],
    [0,120,width,56],[10,120,(width-10)/2,active(i)?32:24],
    [0,176,80,24],[0,216,160,48],
  ];
}
function checkStyle(elements,i,palette) {
  const rgba=hex=>[...Buffer.from(hex+'ff','hex')];
  const bytes=values=>values.map(v=>Math.round(v*255));
  assert.deepEqual(elements[4].boxModel.padding,[0,0,0,10]);
  for(const [index,hex] of palette.slice(0,4))assert.deepEqual(bytes(elements[index].background),rgba(hex));
  for(const index of [2,4,5]){
    assert.equal(elements[index].computed.fontSize,20);
    assert.deepEqual(bytes(elements[index].computed.color),rgba(active(i)?'126b5b':'6e49a8'));
  }
}
await verifyLayout({
  entry:import.meta.url,projectURL:new URL('../../examples/cascade/',import.meta.url),
  labels:['변수 설정','변수 제거'],colors,tags,displays,layout,checkStyle,tolerance:0.01,
});
