// 본 시험 앱의 Svelte 번들에 대해 문서 변경과 onMount 조회 순서만 기록한다.
// 이 함수는 앱 코드를 실행한다. 별도 세션의 OS 측정과 구별한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
import {digest} from '../../src/graph-files.mjs';

assert.equal(process.argv.length,3);
const source=readFileSync(process.argv[2],'utf8');
const nodes=new Map(),steps=[];
let next=3;
const spinon={
  __internal:{
    // 비어 있는 html > body > main#app을 제공한다.
    readDocument(kind,id){
      if(kind===8)return {value:++next};
      if(kind===3)return {value:Number(id<3)};
      if(kind===4)return {value:id+1};
      if(kind===1)return {text:['','HTML','BODY','MAIN'][id]};
      if(kind===7)return {text:'app'};
      throw Error('알 수 없는 조회 '+kind);
    },
    claimRenderer:()=>ops=>{
      for(const op of ops){
        if(op.type==='setAttribute'&&op.name==='id')nodes.set(op.value,new EventTarget());
      }
      steps.push(['batch',ops.length,[...nodes.keys()]]);
      return {documentRevision:steps.length,renderTreeRevision:steps.length};
    },
  },
  onEvent(){},
};
const document=new EventTarget();
document.getElementById=id=>{
  steps.push(['query',id,nodes.has(id)]);
  return nodes.get(id)??null;
};
let status='ok';
try{
  runInNewContext(source,{spinon,document,console,Event,EventTarget,AbortController,URL,
    setTimeout,clearTimeout,queueMicrotask,performance,TextEncoder,TextDecoder,structuredClone},
    {microtaskMode:'afterEvaluate',timeout:5000});
}catch(error){
  status=error.message;
}
console.log(JSON.stringify({sha256:digest(source),status,steps},null,2));
