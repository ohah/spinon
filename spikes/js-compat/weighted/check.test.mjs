import assert from 'node:assert/strict';
import test from 'node:test';
import {check} from './check.mjs';
import {verify} from './sources.mjs';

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

test('포화 관측은 대기 등급과 수락·거절·회수 및 단계 순서를 독립적으로 확인한다',()=>{
  const stats=(phase,peak,depth,accepted,full,removed)=>{
    const commands={};
    for(const name of ['script','modules','external','button','presented','text','viewport','style','snapshot']){
      commands[name]={accepted:0,removed:0,full:0,failed:0};
    }
    commands.script={accepted,full,removed,failed:0};
    return 'stats '+phase+' '+JSON.stringify({
      version:'0.1.0-draft',capacity:64,depth,peak,commands,stopped:false,
      selected:{frame:0,timer:0,network:0,settings:0},
    });
  };
  const rows=fixture().split('\n');
  rows.splice(1,0,stats('start',0,[0,0,0],0,0,0),stats('full',64,[42,16,6],65,1,1));
  rows.push(stats('after',64,[0,0,0],66,1,66));
  const input=rows.join('\n');
  assert.deepEqual(verify(input,'strict'),{first:59,rejected:64,depth:[42,16,6]});
  for(const [from,to] of [
    ['stats start','stats full'],['"peak":64','"peak":63'],['42,16,6','41,16,7'],
    ['"accepted":65','"accepted":64'],['"full":1','"full":0'],['"failed":0','"failed":1'],
    ['"removed":66','"removed":65'],['"timer":0','"timer":1'],['"settings":0','"settings":1'],
    ['"external":','"unexpected":'],['"version":"0.1.0-draft"','"version":"0.2.0"'],
  ]){
    assert.ok(input.includes(from));
    assert.throws(()=>verify(input.replace(from,to),'strict'));
  }
  assert.throws(()=>verify(rows.slice(0,-1).join('\n'),'strict'));
});
