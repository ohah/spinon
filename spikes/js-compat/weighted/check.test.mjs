import assert from 'node:assert/strict';
import test from 'node:test';
import {check} from './check.mjs';

function fixture(){
  const start='start queue_policy=strict-priority-fifo queue_capacity=64 owner_tid=7';
  const blocker='blocker seq=1 early=1 ended=0 cancel=0 result=-8 status=-8 owner_tid=7';
  const done='result=0 status=0 owner_tid=7 callback_tid=7 caller_tid=12 created_nodes=1 callback_count=1';
  const rows=Array.from({length:64},(_,i)=>'request id='+i+' seq='+(i+2)+' last_node_id='+(i+1)+' '+done);
  const rejected='request id=64 result=-5 capacity=64';
  return [start,blocker,...rows,rejected,'after seq=67 last_node_id=65 '+done].join('\n');
}

test('실행 순서, 소유 스레드, 중복 접수와 거절된 호출의 부작용을 대조한다',()=>{
  const input=fixture();
  assert.equal(check(input,'strict'),59);
  for(const [before,after] of [
    ['early=1','early=0'],['id=3 seq=5','id=3 seq=4'],['last_node_id=5 ','last_node_id=4 '],
    ['callback_tid=7','callback_tid=12'],['result=-5','result=-1'],['capacity=64\nafter','capacity=64 last_node_id=65\nafter'],
    ['last_node_id=65','last_node_id=66'],['strict-priority-fifo','weighted-8-4-1-fifo'],
  ]){
    assert.throws(()=>check(input.replace(before,after),after.startsWith('weighted-')?'weighted':'strict'));
  }
});
