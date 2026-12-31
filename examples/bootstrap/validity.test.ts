import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {createContext,runInContext} from "node:vm";
import {readFacade} from "./read-facade.ts";

const oracle=JSON.parse(readFileSync(new URL(
  "../../spec/internal/evidence/c20-validity-2026-12-31/chrome.json",import.meta.url),"utf8"));

// 검사 대상과 실패 비트의 계산은 Rust에서 검사한다. 여기서는 V8에 넣을 코드로 객체 수명과 이벤트 순서를 대조한다.
function fixture() {
  const wrappers=new Map<number,object>();
  const masks=new Map<number,number>([[1,3],[2,1]]);
  const messages=new Map<number,string>();
  const api={
    commitDocumentBatch(ops:{type:string,node:number,message:string}[]){
      assert.equal(ops.length,1);
      const {type,node,message}=ops[0];
      assert.equal(type,"setCustomValidity");
      assert.equal(typeof message,"string");
      const mask=masks.get(node);
      assert.ok(mask!==undefined);
      masks.set(node,(mask&~4)|(message?4:0));
      messages.set(node,message);
      return {changed:true};
    },
    getNodeWrapper(id:number){return wrappers.get(id);},
    registerNodeWrapper(id:number,node:object){wrappers.set(id,node);return true;},
    unregisterNodeWrapper(id:number){return wrappers.delete(id);},
    readDocument(kind:number,id:number,index:number){
      switch(kind){
        case 1:return {value:1,text:id===3?"DIV":"INPUT"};
        case 2:return {exists:id!==0,value:id===3?0:3};
        case 3:return {value:id===0?1:id===3?2:0};
        case 4:return {exists:id===0||id===3,value:id===0?3:1+index};
        case 15:return {text:index===0?"http://www.w3.org/1999/xhtml":id===3?"div":"input"};
        case 25:return {exists:masks.has(id),value:masks.get(id)};
        case 26:return {exists:masks.has(id),value:masks.get(id),text:messages.get(id)??""};
        default:throw Error("예상하지 않은 조회 "+kind);
      }
    },
  };
  const context=createContext({performance,spinon:{__internal:api},fill:()=>masks.set(1,1)});
  const run=(code:string)=>runInContext(code,context);
  const install=run(readFacade());
  const script=(name:string)=>{
    const source=readFileSync(new URL("../../native/v8/src/spinon_"+name+".inc",import.meta.url),"utf8").trim();
    assert.ok(source.startsWith('R"SPINONJS(')&&source.endsWith(')SPINONJS"'));
    return run(source.slice('R"SPINONJS('.length,-')SPINONJS"'.length));
  };
  script("abort_facade")(()=>{},script("error_events"),()=>false,install,script("input_events"));
  run("const parent=document.firstChild,x=parent.firstChild,y=parent.lastChild,old=x.validity");
  return {run,read:(code:string)=>JSON.parse(run("JSON.stringify("+code+")")),masks};
}

test("입력 상태 객체는 같은 입력을 유지하고 속성 설명자와 잘못된 수신자를 구별한다",()=>{
  const {run,read,masks}=fixture();
  run(`
    function describe(proto,key){
      const d=Object.getOwnPropertyDescriptor(proto,key),fn=d.get||d.value;
      let error;
      try{fn.call({});}catch(e){error=e.name;}
      return [key,d.enumerable,d.configurable,!!d.set,fn.name,fn.length,error];
    }
    let error;
    try{new ValidityState();}catch(e){error=e.name;}
  `);
  assert.deepEqual(read(`[...['willValidate','validity','checkValidity'].map(k=>describe(HTMLInputElement.prototype,k)),
    ...['valueMissing','valid'].map(k=>describe(ValidityState.prototype,k))]`),oracle.descriptors);
  assert.deepEqual(read("[Object.prototype.toString.call(old),old instanceof ValidityState,error,old!==y.validity]"),oracle.identity);
  for(const [key,bits] of [['missing',3],['filled',1],['locked',0],['datalist',2],['restored',3]] as const){
    masks.set(1,bits);
    const flags=read("[x.willValidate,old.valueMissing,old.valid,x.checkValidity(),old===x.validity].map(Number).join('')");
    const s=oracle.rows[key];
    assert.equal(flags,s.slice(0,3)+s[5]+s[7],key);
    assert.equal(run("y.validity.valid"),true);
  }
  masks.delete(1);
  for(const code of ["old.valid","old.valueMissing","x.willValidate","x.checkValidity()"]){
    assert.throws(()=>run(code),{name:"NotSupportedError"});
  }
  assert.throws(()=>run("HTMLInputElement.prototype.checkValidity.call(parent)"),{name:"TypeError"});
  assert.throws(()=>run("Object.getOwnPropertyDescriptor(ValidityState.prototype,'valid').get.call(x)"),{name:"TypeError"});
});

test("검사 실패의 전파와 취소, 처리기 안에서 값을 채운 뒤 두 번째 검사 결과를 구분한다",()=>{
  const {run,read}=fixture();
  run(`
    const events=[];
    function record(e){
      events.push([e.currentTarget===x?'field':'parent',e.type,e.target===x,e.eventPhase,e.isTrusted,
        e.bubbles,e.cancelable,e.composed,e.defaultPrevented]);
    }
    parent.addEventListener('invalid',record,true);
    parent.addEventListener('invalid',record);
    x.addEventListener('invalid',e=>{record(e);e.preventDefault();fill();},{once:true});
    x.addEventListener('invalid',record);
    x.dispatchEvent=()=>{throw Error("앱 메서드 호출");};
    x.matches=()=>true;
  `);
  assert.deepEqual(read("[x.checkValidity(),x.checkValidity()]"),oracle.results);
  assert.deepEqual(read("events"),oracle.events);
  assert.equal(run("old.valid && !old.valueMissing"),true);
});

test("앱 오류, 필수 오류와 검사 제외는 각각 유지되며 실패 처리기에서 오류를 지울 수 있다",()=>{
  const {run,read,masks}=fixture();
  const state=()=>read("[old.valueMissing,old.customError,old.valid,x.validationMessage,y.validity.valid]");
  assert.deepEqual(state(),[true,false,false,"이 입력란을 작성하세요.",true]);
  run("x.setCustomValidity('이미 사용 중')");
  assert.deepEqual(state(),[true,true,false,"이미 사용 중",true]);
  masks.set(1,4);
  assert.deepEqual(state(),[false,true,false,"",true]);
  assert.equal(run("x.checkValidity()"),true);
  masks.set(1,5);
  run("let count=0;x.addEventListener('invalid',()=>{count++;x.setCustomValidity('');})");
  assert.deepEqual(read("[x.validationMessage,x.checkValidity(),count,x.checkValidity(),count]"),
    ["이미 사용 중",false,1,true,1]);
  assert.deepEqual(state(),[false,false,true,"",true]);
  masks.delete(1);
  for(const code of ["old.customError","x.validationMessage"]){
    assert.throws(()=>run(code),{name:"NotSupportedError"});
  }
});

test("문구 변환 실패와 한도 초과 뒤에도 마지막으로 성공한 오류를 읽는다",()=>{
  const {run}=fixture();
  run("x.setCustomValidity('\\0\\ud800')");
  for(const code of ["x.setCustomValidity()","x.setCustomValidity(Symbol())",
    "HTMLInputElement.prototype.setCustomValidity.call(parent,'a')"]){
    assert.throws(()=>run(code),{name:"TypeError"});
  }
  assert.throws(()=>run("x.setCustomValidity('a'.repeat(1048577))"),{name:"QuotaExceededError"});
  assert.equal(run("x.validationMessage"),"\0\ud800");
  assert.throws(()=>run("x.setCustomValidity({toString(){x.setCustomValidity('보존');throw new RangeError();}})"),
    {name:"RangeError"});
  assert.equal(run("x.validationMessage"),"보존");
});
