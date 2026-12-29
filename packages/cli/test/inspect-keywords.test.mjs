import {test} from 'node:test';
import assert from 'node:assert/strict';
import {runInNewContext} from 'node:vm';
import keywords from '../src/inspect-keywords.json' with {type:'json'};
import {parseDocumentTree,parseWebTree} from '../src/tree.mjs';
import {publish,query} from '../src/session.mjs';
import {observeDocument} from '../src/web-tree.mjs';

const detail=[null,16,null,'block','border-box','static',1,'visible','visible','visible','auto','auto'];
const codes=[...keywords.map(()=>0),462.5];
const rows=(...rest)=>[[1,0,'main',false,null,null,[...detail,...rest]]];
const web=(...rest)=>parseWebTree([1,[100,200],[0,0],rows(...rest),1]);
const mobile=(...rest)=>parseDocumentTree(JSON.stringify([13,1,20,[1,1,2,[100,200],[0,0],rows(...rest),1]]),'13');

test('양쪽 트리에서 예전 상세와 규칙을 보존하고 숫자 목록 경계를 검사한다',()=>{
  assert.equal(keywords.length,21);
  for(const parse of [web,mobile]){
    assert.equal(parse().nodes[0].styleCodes,undefined);
    assert.deepEqual(parse([1,1]).nodes[0].ruleMatch,[1,1]);
    assert.equal(parse(null),null);
    assert.equal(parse(null,codes).nodes[0].ruleMatch,undefined);
    assert.deepEqual(parse([3,2,4],codes).nodes[0].ruleMatch,[3,2,4]);
    assert.equal(parse([3,2,2],codes),null);
    assert.equal(parse(null,codes,0),null);
    for(const invalid of [[],null,{},'입력',codes.slice(1),[...codes,1]])assert.equal(parse(null,invalid),null);
    for(const [i,[,values]] of keywords.entries()){
      assert.ok(parse(null,codes.with(i,values.length-1)));
      assert.ok(parse(null,codes.with(i,null)));
      for(const bad of [values[0],-1,0.2,'0',values.length,true,[]])assert.equal(parse(null,codes.with(i,bad)),null);
    }
    for(const v of [null,1,1000])assert.ok(parse(null,codes.with(-1,v)));
    for(const v of [0,0.5,1000.5,'700',false,{}])assert.equal(parse(null,codes.with(-1,v)),null);
  }
});

test('숫자 목록은 일반 조회와 로그에서 숨기고 네 방향을 모두 알 때만 축약한다',t=>{
  let session;
  const dev=publish({platform:'web',id:'local'},'web',e=>{session=e.session;},process.cwd(),true);
  t.after(()=>dev.close());
  dev.build({files:[{}]});
  const read=opts=>query('inspect',{session,...opts});
  for(const [sides,expected] of [
    [[2,2,2,2],'solid'],[[2,3,2,3],'solid dotted'],[[2,3,4,3],'solid dotted dashed'],
    [[2,3,4,5],'solid dotted dashed double'],[[null,3,4,5],undefined],
  ]){
    const values=[...codes.slice(0,-5),...sides,codes.at(-1)];
    dev.document(web(null,values));
    const data=read({node:'1',styles:true});
    assert.deepEqual(data,read({selected:true,styles:true}));
    for(const view of [data,read(),read({selected:true}),query('logs',{session})]){
      assert.doesNotMatch(JSON.stringify(view),/styleCodes/);
    }
    assert.equal(read().nodes[0].resolvedStyle,undefined);
    const css=data.nodes[0].resolvedStyle;
    assert.equal(css['font-weight'],'462.5');
    assert.equal(css['border-style'],expected);
    assert.equal(css['border-top-style'],expected?'solid':undefined);
  }
  dev.document(web(null,codes.map(()=>null)));
  const empty=read({node:'1',styles:true}).nodes[0];
  dev.document(web());
  assert.deepEqual(empty,read({node:'1',styles:true}).nodes[0]);
});

test('웹에서 허용한 값만 보내며 큰 장면에서는 키워드부터 뺀다',async()=>{
  const style=new Proxy({
    color:'rgb(0, 0, 0)',backgroundColor:'rgb(47, 64, 0)',display:'block',width:'50px',height:'25px',
    fontSize:'16px',opacity:'1',boxSizing:'border-box',position:'static',zIndex:'auto',fontWeight:'500',
    overflowX:'visible',overflowY:'visible',visibility:'visible',pointerEvents:'auto',
    getPropertyValue:name=>name==='cursor'?'url(private)':keywords.find(([key])=>name===key)[1][0],
  },{get:(s,k)=>s[k]??'0px'});
  const element={localName:'p',getClientRects:()=>[1],getBoundingClientRect:()=>({x:0,y:20,width:50,height:25})};
  const root={...element,localName:'main'};
  const observer=class {observe(){} disconnect(){}};
  let packet,capture;
  const context={
    document:{getElementById:()=>root},getComputedStyle:()=>style,innerWidth:400,innerHeight:800,scrollX:0,scrollY:0,
    fetch:async (_,arg)=>{if(arg.body!=='open')packet=arg.body;return {ok:true,text:async()=>'page'};},
    MutationObserver:observer,ResizeObserver:observer,requestAnimationFrame:f=>{capture=f;return 1;},
    addEventListener(){},removeEventListener(){},cancelAnimationFrame(){},
  };
  const observe=runInNewContext('('+observeDocument.toString()+')',context);
  const stop=await observe('/tree',{ids:new WeakMap(),serial:0},keywords);
  capture();
  assert.doesNotMatch(packet,/private/);
  const first=parseWebTree(JSON.parse(packet)).nodes[0];
  assert.deepEqual(first.styleCodes,codes.with(0,null).with(-1,500));
  for(let i=1;i<256;i++)root.lastChild={...element,previousSibling:root.lastChild};
  capture();
  assert.ok(Buffer.byteLength(packet)<=65536);
  const tree=parseWebTree(JSON.parse(packet));
  assert.equal(tree.nodes.length,256);
  for(const node of tree.nodes){
    assert.equal(node.computed.fontSize,16);
    assert.equal(node.styleCodes,undefined);
  }
  stop();
});
