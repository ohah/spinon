import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';

function parse(line){
  const [kind,...fields]=line.split(/\s+/);
  const out={kind};
  for(const field of fields){
    const [key,value]=field.split('=');
    if(value===undefined)continue;
    assert.ok(!Object.hasOwn(out,key),key);
    out[key]=/^-?\d+$/.test(value)?Number(value):value;
  }
  return out;
}

export function check(raw,policy){
  const lines=raw.trim().split(/\r?\n/).map(parse);
  assert.equal(lines.length,68);
  const [start,block]=lines;
  const after=lines.at(-1);
  const requests=lines.slice(2,-1);
  const weighted=policy==='weighted';
  assert.equal(start.kind,'start');
  assert.equal(start.queue_policy,weighted?'weighted-8-4-1-fifo':'strict-priority-fifo');
  assert.equal(start.queue_capacity,64);
  assert.ok(Number.isSafeInteger(start.owner_tid)&&start.owner_tid>0);
  assert.deepEqual([block.kind,block.seq,block.early,block.ended,block.cancel,block.result,block.status],
    ['blocker',1,1,0,0,-8,-8]);
  assert.equal(block.owner_tid,start.owner_tid);
  for(const [i,row] of requests.entries()){
    assert.deepEqual([row.kind,row.id],['request',i]);
  }
  const rejected=requests.filter(r=>r.result!==0);
  assert.equal(rejected.length,1);
  assert.deepEqual([rejected[0].result,rejected[0].capacity,rejected[0].last_node_id],[-5,64,undefined]);
  assert.deepEqual([after.kind,after.seq,after.last_node_id],['after',67,65]);
  const accepted=requests.filter(r=>r.result===0).sort((a,b)=>a.seq-b.seq);
  for(const [i,row] of [...accepted,after].entries()){
    assert.ok(Number.isSafeInteger(row.seq)&&row.seq>=2&&row.seq<=i+3);
    assert.ok(!i||row.seq>accepted[i-1].seq);
    assert.deepEqual([row.status,row.result,row.created_nodes,row.owner_tid,row.callback_tid,row.callback_count],
      [0,0,1,start.owner_tid,start.owner_tid,1]);
    assert.notEqual(row.caller_tid,row.owner_tid);
  }

  // 실행 완료 시각 대신 JS가 증가시킨 번호로 실제 순서를 읽는다.
  const queues=[[],[],[]];
  for(const row of accepted)queues[row.id<42?0:row.id<58?1:2].push(row);
  const firstBackground=queues[2][0].last_node_id;
  let next=1;
  while(next<=64){
    for(const [index,queue] of queues.entries()){
      const count=weighted?[8,4,1][index]:64;
      for(const task of queue.splice(0,count))assert.equal(task.last_node_id,next++);
    }
  }
  return firstBackground;
}

if(import.meta.main){
  for(const platform of ['ios','android'])for(const policy of ['strict','weighted']){
    const turns=[];
    for(let i=1;i<=5;i++){
      const path=join(process.argv[2],platform+'-'+policy+'-'+i+'.txt');
      turns.push(check(readFileSync(path,'utf8'),policy));
    }
    console.log(platform,policy,turns.join(','));
  }
}
