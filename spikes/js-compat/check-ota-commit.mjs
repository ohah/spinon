// 새 모바일 프로세스를 실행하지 않고 저장한 콜백, 실행 번호, 보고 순서를 함께 확인한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';

assert.equal(process.argv.length,3);
const read=name=>readFileSync(join(process.argv[2],name+'.log'),'utf8');
const values=(lines,key)=>lines.filter(line=>line.startsWith(key+'=')).map(line=>JSON.parse(line.slice(key.length+1)));
const linesFor=(lines,prefix)=>lines.filter(line=>line.startsWith(prefix));

function inspect(rows,platform,tool,stream){
  const [header]=values([rows[0]],'react');
  const {id}=header;
  assert.match(id,/^local:[0-9a-f-]{36}$/);
  assert.deepEqual(header,{tool,platform,id,chunks:tool==='vite'?2:3});
  assert.deepEqual(linesFor(rows.slice(1),'react='),Array(4).fill('react=B->B+ lazy=ok'));
  assert.deepEqual(linesFor(rows,'platform='),[
    '1 A','2 B','4 B','6 B','7 E','8 B','9 A','10 F','11 F','12 F','1 A',
  ].map(s=>'platform='+platform+' attempt='+s.replace(' ',' document=')));
  assert.deepEqual(linesFor(rows,'report-state '),['report-state platform='+platform+' flush=-5 calls=1 preserved=1']);
  assert.deepEqual(values(rows,'record'),[
    {stage:'restart',snapshotId:'F',attempt:10,highWater:9,pending:[3,5,7,8]},
    {stage:'report-state',snapshotId:'F',attempt:11,highWater:9,pending:[3,5,7,8]},
    {stage:'online',snapshotId:'F',attempt:12,highWater:9,pending:[]},
  ]);
  const order=rows.filter(r=>/^(record=|report-state |online=|ack=|damaged=)/.test(r))
    .map(line=>line.split(/[= ]/)[0]);
  assert.deepEqual(order,['record','report-state','record','online','record','ack','damaged']);
  assert.deepEqual(linesFor(rows,'online='),['online=ok reports=4 retried=1 remaining=0']);
  assert.deepEqual(values(rows,'ack'),[[
    {attempt:3,snapshotId:'C',reason:'javascript',fallback:id,highWater:4},
    {attempt:5,snapshotId:'D',reason:'timeout',fallback:id,highWater:6},
    {attempt:7,snapshotId:'E',reason:'interrupted',fallback:id,highWater:8},
    {attempt:8,snapshotId:id,reason:'unhealthy',fallback:'A',highWater:8},
  ]]);
  assert.deepEqual(values(rows,'requests'),stream?[['cut','forged','B','B','C','C','D','E','F','F']]:[]);
  assert.deepEqual(linesFor(rows,'damaged='),['damaged=protected builtin-only=ok']);
}
assert.match(read('before'),/^report-state platform=ios flush=1 calls=2 preserved=0$/m);
for(const mode of ['folder','stream']){
  const groups=read(mode).trimEnd().split(/\n(?=react=\{)/);
  assert.equal(groups.length,4);
  let index=0;
  for(const tool of ['vite','rspack'])for(const platform of ['ios','android']){
    const text=groups[index++];
    const check=data=>inspect(data.split('\n'),platform,tool,mode==='stream');
    check(text);
    for(const [from,to] of [['preserved=1','preserved=0'],['calls=1','calls=2'],['"attempt":11','"attempt":10'],
      ['"pending":[3,5,7,8]','"pending":[5,7,8]'],['"pending":[]','"pending":[8]'],['"reason":"interrupted"','"reason":"timeout"']]){
      assert.throws(()=>check(text.replaceAll(from,to)),assert.AssertionError);
    }
    console.log(mode,tool,platform,'실행 10→11→12, 보고 대기 4→4→0');
  }
}
