import test from 'node:test';
import assert from 'node:assert/strict';
import { publish, query } from '../src/session.mjs';
import { parseDocumentTree } from '../src/tree.mjs';

const layout = [[3.5,-2,4,8],12,7,[0,.5,1,1]];
const row = i => [i,1,'button',false,layout];
const app = [1,0,'main',false,null];
const packet = (rows, frame=1) => JSON.stringify([42,frame,120,[2,4,2.5,[400,810],[0,6],rows]]);
const parse = rows => parseDocumentTree(packet(rows),'42');

test('부분 트리, 중복 ID, 원문, 예상 밖의 레이아웃과 이전 프로세스를 거절한다',()=>{
  for (const rows of [[],[app,app],[row(2)],[app,[2,3,'button',false,null],row(3)],
    [app,[2,2,'button',false,null]],[app,[2,1,'main',false,null]],[app,[2,1,'input','원문',null]],
    [app,[2,1,'사용자 태그',false,null]],[app,[...row(2),'입력값']],[app,row(0)],
    [app,[2,1,'button',false,[[1,1,-1,1],2,3,null]]],
    [app,[2,1,'button',false,[[1,1,1,1],2,3,[0,0,0,2]]]]]) assert.equal(parse(rows),null);
  assert.equal(parseDocumentTree(packet([app]),'43'),null);
  for (const bad of [packet([app],0),packet([app]).slice(0,-1),' '.repeat(65536)+packet([app]),'{}','']) {
    assert.equal(parseDocumentTree(bad,'42'),null);
  }
});

test('256개 노드를 반복해도 최신 장면만 보관하고 이전 revision과 교체 중인 장면은 거절한다',t=>{
  const rows = [app,...Array.from({length:255},(_,i)=>row(i+2))];
  assert.equal(parse([...rows,row(257)]),null);
  let session;
  const dev = publish({platform:'ios',id:'simulator'},'preview',event=>{session=event.session;});
  t.after(()=>dev.close());
  const report = {buildMs:2,files:[{bytes:20,sha256:'abc'}]};
  dev.build(report);
  const tree = parse(rows);
  for (let i=1; i<=105; i++) dev.document({...tree,frame:i});
  const read = options => query('inspect',{session,...options});
  assert.equal(read().nodes.length,256);
  assert.equal(read().frame,105);
  const {nodes} = read({node:'99',revision:'105'});
  assert.equal(nodes.length,1);
  assert.equal(nodes[0].node,99);
  assert.deepEqual(nodes[0].bounds,layout[0]);
  const logs = query('logs',{session,limit:100});
  assert.ok(logs.events.every(e=>e.count===256 && !e.nodes));
  assert.throws(()=>read({revision:'104'}),{code:'STALE'});
  assert.throws(()=>read({node:'257'}),{code:'STALE'});
  dev.invalidate();
  assert.throws(()=>read(),{code:'STALE'});
  dev.document(tree);
  dev.build(report);
  assert.throws(()=>read(),{code:'STALE'});
});
