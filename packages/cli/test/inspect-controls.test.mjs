import assert from 'node:assert/strict';
import test from 'node:test';
import {applyControls} from '../src/inspect-controls.mjs';

const node=(id,tag,parent=1,disabled=false)=>({node:id,tag,parent,disabled});
const tags=()=>[node(1,'main',0),node(2,'p'),node(3,'input'),node(4,'button'),
  node(5,'button',1,true),node(6,'ul'),node(7,'li',6),node(8,'li',6),
  node(9,'p',8),node(10,'#text',9),node(11,'button'),node(12,'li',1)];
const controls=[[2,11],[3,8],[4,13],[5,0],[6,8],[7,9],[8,9]];

test('표시한 컨트롤의 번호, 이름 유무, 동작과 목록을 원문 없이 옮긴다',()=>{
  const tree=tags();
  assert.ok(applyControls(tree,controls));
  assert.deepEqual(tree[1].accessibility,{role:'staticText',order:0,hasName:true,
    enabled:true,screenTitle:true,backTarget:false});
  assert.equal(tree[2].accessibility.hasName,false);
  assert.equal(tree[3].accessibility.backTarget,true);
  assert.equal(tree[4].accessibility.enabled,false);
  assert.equal(tree[5].accessibility.role,'list');
  assert.equal(tree[7].accessibility.order,6);
  assert.equal(tree[7].accessibility.role,'listitem');
  for(const index of [0,8,9,10,11])assert.equal(tree[index].accessibility,null);
});

test('컨트롤 출처와 순서 및 비트가 잘못되면 부분 결과도 남기지 않는다',()=>{
  for(const rows of [
    null,{},[[1,8]],[[10,8]],[[0,8]],[[13,8]],[[2]],[[3,8,0]],[[2,11],[2,11]],
    [[3,8],[2,8]],[[7,9]],[[6,8]],[[6,8],[9,9]],[[6,8],[12,9]],[[6,8],[7,8]],
    [[2,10]],[[2,11],[9,11]],[[4,12],[11,12]],[[4,10]],[[5,4]],[[5,8]],[[2,13]],
    ...[false,'8',null,8.5,-1,16,2**53,{},[]].map(v=>[[3,v]]),
    ...[true,'3',null,3.1,-1,2**53,{},[]].map(v=>[[v,8]]),
  ]){
    const tree=tags();
    assert.equal(applyControls(tree,rows),false,JSON.stringify(rows));
    assert.deepEqual(tree,tags());
  }
});
