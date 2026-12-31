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

test('선택은 같은 화면의 요소만 가리키며 일반 앱과 새 장면에 남지 않는다',async t=>{
  const {parseWebTree} = await import('../src/tree.mjs');
  const rows = [app,row(2),[3,2,'#text',false,null]];
  const mobile = id => parseDocumentTree(JSON.stringify([42,1,12,[1,1,1,[400,810],[0,0],rows,id]]),'42');
  const web = id => parseWebTree([1,[400,810],[0,0],[app,[2,1,'input',false,null],rows[2]],id]);
  for (const decode of [web,mobile]) {
    for (const id of [3,4,-1,0.5,'2',{},null]) assert.equal(decode(id),null);
    assert.equal(decode(0).selected,undefined);
    assert.equal(decode(2).selected,2);
  }
  for (const pick of [false,true]) {
    let session;
    const dev = publish({platform:'ios',id:'simulator'},'preview',e=>{session=e.session;},process.cwd(),pick);
    t.after(()=>dev.close());
    dev.build({files:[{}]});
    const selected = revision => query('inspect',{session,revision,selected:true});
    dev.document(mobile(2));
    if (pick) assert.deepEqual(selected('1').nodes,[mobile(2).nodes[1]]);
    else assert.throws(()=>selected('1'),{code:'STALE'});
    dev.document(mobile(0));
    assert.throws(()=>selected('1'),{code:'STALE'});
    assert.throws(()=>selected('2'),{code:'STALE'});
  }
});

test('계산값은 허용한 키워드·색·유한한 사방 값만 읽으며 음수 여백은 보존한다',()=>{
  const model = [[280,66],[-2,4,6,8],[2,2,2,2],[4,10,8,6]];
  const style = [model,26,[.2,.4,.6,1],'block','border-box','static',.75,'visible','auto','clip',-3,'none'];
  const decode = details => parse([app,[...row(2),null,details]]);
  const entry = decode(style).nodes[1];
  assert.deepEqual(entry.boxModel.contentSize,[260,50]);
  assert.deepEqual(entry.boxModel.margin,[-2,4,6,8]);
  assert.equal(entry.computed.pointerEvents,'none');
  assert.equal(entry.computed.zIndex,-3);
  assert.equal(decode([null,...style.slice(1)]).nodes[1].boxModel,null);
  assert.equal(parse([app,[2,1,'#text',false,null,null,style]]),null);
  for (const [key,value] of [[0,[]],[1,-1],[1,null],[2,[0,0,0,2]],[3,'임의 문자열'],[4,' '],
    [5,'none'],[6,1.1],[7,2],[8,' '],[9,' '],[10,'3'],[10,2147483648],[11,' ']]) {
    assert.equal(decode(style.with(key,value)),null);
  }
  for (const [key,value] of [[0,[-5,8]],[1,[1,2,null,4]],[2,[1,2,-2,4]],[3,[2,3,4,-1]]]) {
    assert.equal(decode(style.with(0,model.with(key,value))),null);
  }
});

test('제출 장면의 변경 번호는 선택 여부와 무관하고 세션의 보고 번호와 구별한다',t=>{
  const rows=[app,row(2)];
  const fields=[3,5,7,11,13,17];
  const receive=(picked,values=fields)=>parseDocumentTree(JSON.stringify(
    [42,24,120,[2,4,2.5,[400,810],[0,6],rows,picked,values]]),'42');
  const key={generation:3,document:2,render:4,style:5,environment:7,intrinsicSize:11,scroll:13,sequence:17};
  assert.deepEqual(receive(0).sceneKey,key);
  assert.equal(receive(0).selected,undefined);
  assert.equal(receive(2).selected,2);
  assert.equal(receive(3),null);
  assert.equal(receive(null),null);
  assert.equal(Object.hasOwn(parse(rows),'sceneKey'),false);
  for(const field of [null,{},[],fields.slice(1),[...fields,19]])assert.equal(receive(0,field),null);
  for(const i of fields.keys())for(const value of ['1',false,-1,1.5,2**53,null])
    assert.equal(receive(0,fields.with(i,value)),null);
  let session;
  const dev=publish({platform:'ios',id:'test'},'preview',event=>{session=event.session;});
  t.after(()=>dev.close());
  dev.build({buildMs:1,files:[{bytes:20,sha256:'abc'}]});
  dev.document(receive(2));
  const result=query('inspect',{session});
  assert.equal(result.generation,1);
  assert.equal(result.revision,1);
  assert.equal(result.frame,24);
  assert.deepEqual(result.sceneKey,key);
  const event=query('logs',{session}).events.at(-1);
  assert.equal(event.type,'document-frame');
  assert.deepEqual(event.sceneKey,key);
  assert.equal(event.nodes,undefined);
  assert.equal(event.selected,undefined);
});

test('모바일 컨트롤을 검증한 보고에서만 접근성 정보를 꺼낸다',async()=>{
  const {parseWebTree}=await import('../src/tree.mjs');
  const rows=[app,row(2)];
  const key=[1,0,0,0,0,5];
  const receive=(...suffix)=>parseDocumentTree(JSON.stringify(
    [42,1,12,[1,1,1,[400,810],[0,0],rows,...suffix]]),'42');
  for(const scene of [receive(),receive(2),receive(0,key),parseWebTree([1,[400,810],[0,0],[app,[2,1,'button',false,null]],0])]){
    assert.ok(scene.nodes.every(n=>!Object.hasOwn(n,'accessibility')));
  }
  for(const controls of [[['입력 원문',8]],[[2,'이름']],[[2,9],[2,9]],[[3,8]],[[2,16]],null]){
    assert.equal(receive(0,key,controls),null);
  }
  assert.equal(receive(0,key,[],[]),null);
  assert.equal(receive(0,null,[]),null);
  assert.equal(receive(0,key,[]).nodes[1].accessibility,null);
  const scene=receive(2,key,[[2,9]]);
  assert.equal(scene.selected,2);
  assert.equal(scene.nodes[1].accessibility.hasName,true);
});

test('명령 통계의 출처와 정책·남은 수·접근성 및 오류 경계를 확인한다',t=>{
  const commands={};
  for(const key of ['script','modules','button','external','presented','style','viewport','snapshot','text']){
    commands[key]={accepted:0,removed:0,failed:0,full:0};
  }
  commands.presented={accepted:3,removed:1,failed:1,full:0};
  commands.style.accepted=1;
  const sample={version:'0.1.0-draft',depth:[1,1,0],capacity:64,peak:3,stopped:false,
    selected:{frame:5,network:3,settings:2,timer:9},commands};
  const receive=(stats,weighted=false,controls=[[2,9]])=>parseDocumentTree(JSON.stringify(
    [42,1,12,[1,1,1,[400,810],[0,0],[app,row(2)],2,[1,0,0,0,0,5],controls,[weighted,stats]]]),'42');
  for(const weighted of [false,true]){
    const result=receive(sample,weighted);
    assert.equal(result.nodes[1].accessibility.hasName,true);
    assert.deepEqual(result.scheduler,{...sample,policy:weighted?'weighted-8-4-1-fifo':'strict-priority-fifo'});
  }
  const frameSignals={accepted:12,replaced:4,discarded:2,rejected:9,pending:1};
  const measured={...sample,frameSignals};
  for(const weighted of [false,true]){
    assert.deepEqual(receive(measured,weighted)?.scheduler.frameSignals,frameSignals);
  }
  const empty={...sample,selected:{...sample.selected,frame:0}};
  const rejected={accepted:0,replaced:0,discarded:0,rejected:1,pending:0};
  assert.deepEqual(receive({...empty,frameSignals:rejected})?.scheduler.frameSignals,rejected);
  assert.equal(receive({...empty,frameSignals:{...rejected,accepted:1,replaced:1}}),null);
  for(const update of [null,{},[],{...frameSignals,rejected:-1},{...frameSignals,pending:2,accepted:13},
    {...frameSignals,pending:0},{...frameSignals,epoch:2},{...frameSignals,discarded:1},
    {...frameSignals,replaced:3},{...frameSignals,rejected:2**53},{...frameSignals,accepted:12.5}]){
    assert.equal(receive({...sample,frameSignals:update}),null,JSON.stringify(update));
  }
  assert.equal(receive({...measured,stopped:true}),null);
  const sized=(sizes,stats=sample,...more)=>parseDocumentTree(JSON.stringify(
    [42,1,12,[1,1,1,[400,810],[0,0],[app,row(2)],2,[1,0,0,0,0,5],[[2,9]],[false,stats],sizes,...more]]),'42');
  assert.equal(Object.hasOwn(receive(sample),'sceneSize'),false);
  for(const documentNodes of [2,255,256,257]){
    const current=sized([documentNodes,1,0]);
    assert.deepEqual(current?.sceneSize,{documentNodes,renderBoxes:1,images:0});
    assert.equal(current.selected,2);
    assert.equal(current.scheduler.commands.presented.accepted,3);
    assert.equal(current.nodes[1].accessibility.hasName,true);
  }
  assert.deepEqual(sized([10,4,2]).sceneSize,{documentNodes:10,renderBoxes:4,images:2});
  for(const bad of [[1,2,0],[2,0,0],[2,1,-1],[2.5,1,0],[2,1,null],[2,2**53,0],
    [2,1,'개인 값'],[2,1],[2,1,0,0],{},null])assert.equal(sized(bad),null);
  assert.equal(sized([10,2,0],null),null);
  assert.equal(sized([10,2,0],sample,0),null);
  assert.equal(receive(sample,1),null);
  assert.equal(receive(sample,false,[[2,9],[2,8]]),null);
  for(const change of [
    s=>delete s.commands.text,s=>s.extra='원문',s=>s.commands.body={},s=>s.commands.style.css='원문',
    s=>s.commands.presented.accepted=1,s=>s.commands.script.full=1,s=>s.commands.style.removed=2,
    s=>s.selected.timer=2**53,s=>s.selected.frame=-1,s=>s.selected.settings=0.5,s=>s.selected.network='0',
    s=>s.version='0.1.0',s=>s.peak=0,s=>s.peak=1,s=>s.peak=5,s=>s.peak=65,s=>s.stopped=1,
    s=>s.capacity=63,s=>s.depth=[0,1,1],s=>s.depth=[1,0,1],s=>s.depth=[1,1,1],
    s=>s.depth=[0,2],s=>s.depth=[1,null,0],s=>s.commands.text=null,
  ]){
    const bad=structuredClone(sample);
    change(bad);
    assert.equal(receive(bad),null,String(change));
  }
  let session;
  const dev=publish({platform:'android',id:'test'},'preview',event=>{session=event.session;});
  t.after(()=>dev.close());
  dev.document(sized([256,4,0]));
  assert.equal(query('inspect',{session}).sceneSize.documentNodes,256);
  assert.equal(Object.hasOwn(query('logs',{session}).events.at(-1),'sceneSize'),false);
  dev.document(receive(sample));
  assert.deepEqual(query('inspect',{session}).scheduler.commands,commands);
  dev.document(receive(measured));
  assert.deepEqual(query('inspect',{session}).scheduler.frameSignals,frameSignals);
  assert.equal(Object.hasOwn(query('logs',{session}).events.at(-1),'scheduler'),false);
});
