import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

function integer(n){
  assert.ok(Number.isSafeInteger(n)&&n>0);
}

export function check(run,mode){
  const {control,owners,freed,events,status,terminated,rss,queued,cancel,returned,finished}=run;
  assert.equal(run.mode,mode);
  assert.ok(['shared','dedicated'].includes(mode));
  assert.equal(owners.length,3);
  assert.equal(rss.length,3);
  [control,...owners,...rss,queued,cancel,returned,finished].forEach(integer);
  assert.ok(!owners.includes(control));
  assert.equal(owners[0]===owners[1],mode==='shared');
  assert.equal(owners[0],owners[2]);
  assert.deepEqual(owners,freed);
  assert.deepEqual([status,terminated],[-1,1]);
  assert.equal(events.length,38);
  const ids={A:owners[0],B:owners[1],C:owners[2]};
  const counts={A:0,B:0,C:0};
  const last=new Map();
  for(const [i,event] of events.entries()){
    assert.equal(event.length,4);
    const [label,value,id,time]=event;
    integer(time);
    assert.ok(Object.hasOwn(ids,label));
    assert.equal(id,ids[label]);
    assert.equal(value,++counts[label]);
    assert.ok(time>=(last.get(id)??0));
    last.set(id,time);
    if(i<32){
      assert.ok(label!=='C'&&value<=16);
      if(mode==='shared')assert.equal(label,i%2?'B':'A');
    }
  }
  assert.deepEqual(events.slice(32).map(e=>e.slice(0,2)),
    [['A',17],['B',17],['A',18],['B',18],['C',1],['B',19]]);
  assert.ok(events[32][3]<=queued&&queued<=events[33][3]&&events[33][3]<=finished);
  assert.ok(cancel-queued>=120000&&cancel<=returned);
  assert.ok(events[34][3]>=Math.max(returned,finished));
  for(let i=35;i<38;i++)assert.ok(events[i][3]>=events[i-1][3]);
  if(mode==='shared')assert.ok(returned<=events[33][3]);
  else assert.ok(finished<cancel);
  return {otherUs:finished-queued,cancelUs:returned-cancel,waitUs:cancel-queued,rss};
}

function range(values){
  return [Math.min(...values),Math.max(...values)];
}

export function inspect(root){
  const read=file=>readFileSync(join(root,file),'utf8');
  const starts=read('starts.txt').trim().split('\n');
  assert.equal(starts.length,10);
  const index=new Map();
  let previous=0;
  for(const [i,line] of starts.entries()){
    const [name,time]=line.split(' ');
    const mode=[0,3].includes(i%4)?'dedicated':'shared';
    assert.equal(name,mode+'-'+(1+Math.floor(i/2)));
    assert.ok(Date.parse(time)>=previous);
    previous=Date.parse(time);
    for(const platform of ['android','ios']){
      const key=platform+'-'+mode;
      if(!index.has(key))index.set(key,[]);
      const run=JSON.parse(read(platform+'-'+name+'.json'));
      index.get(key).push(check(run,mode));
    }
  }
  return Object.fromEntries([...index].map(([key,runs])=>[key,{
    runs:runs.length,
    otherUs:range(runs.map(r=>r.otherUs)),
    cancelUs:range(runs.map(r=>r.cancelUs)),
    waitUs:range(runs.map(r=>r.waitUs)),
    rssBytes:[0,1,2].map(i=>range(runs.map(r=>r.rss[i]))),
  }]));
}

if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url)){
  console.log(JSON.stringify(inspect(process.argv[2]),null,2));
}
