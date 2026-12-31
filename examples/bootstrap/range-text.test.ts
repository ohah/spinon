import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { createContext, runInContext } from "node:vm";
import { readFacade } from "./read-facade.ts";
import { observeRangeText } from "./range-text.fixture.mjs";

const oracle = JSON.parse(readFileSync(new URL(
  "../../spec/internal/evidence/u06-range-text-2026-12-31/chrome.json",import.meta.url),"utf8")).observation;

// JS가 보낸 연산을 관찰하는 대역이다. 실제 원자성과 소유권은 Rust 콜백에서 별도로 검사한다.
function fixture() {
  const wrappers = new Map<number, object>();
  const fields = new Map<number, {value:string, present?:boolean, type?:string, range:[number,number,number]}>();
  const writes: unknown[] = [];
  let reject = false;
  const api = {
    getNodeWrapper(id:number) { return wrappers.get(id); },
    registerNodeWrapper(id:number, node:object) { wrappers.set(id,node); return true; },
    unregisterNodeWrapper(id:number) { return wrappers.delete(id); },
    readDocument(kind:number, id:number, index:number, name:string) {
      const field=fields.get(id)!;
      switch (kind) {
        case 1: return {value:1,text:"INPUT"};
        case 7: return {exists:name==="type" && field.type!==undefined,text:field.type};
        case 8: return {value:fields.size+1};
        case 15: return {text:index===0?"http://www.w3.org/1999/xhtml":"input"};
        case 16: return {exists:field.type!=="number",value:field.range[index]};
        case 17: return {text:field.value,value:field.present?2:6};
        default: throw Error("예상하지 않은 조회 "+kind);
      }
    },
    commitDocumentBatch(ops: any[]) {
      assert.equal(ops.length,1);
      const [op]=ops, field=fields.get(op.node)!;
      if (op.type==="createElement") {
        fields.set(op.id,{value:"",range:[0,0,0]});
      } else if (op.type==="setAttribute" && op.name==="type") {
        field.type=op.value;
      } else if (op.type==="setSelectionRange") {
        field.range=[op.start,op.end,op.direction==="backward"?-1:op.direction==="forward"?1:0];
      } else if (op.type==="preserveInputValue") {
        assert.equal(op.value,field.value);
        field.present=true;
      } else if (op.type==="setInputValue") {
        writes.push({...op});
        if (reject) throw Error("소유권 거부");
        field.value=op.value;
        field.present=true;
        field.range=[op.start,op.end,0];
      } else if (op.type==="setAttribute" && op.name==="value") {
        if (!field.present || field.value!==op.value) field.range=[0,0,0];
        field.present=true;
        field.value=op.value;
      } else throw Error("예상하지 않은 변경");
    },
  };
  const context=createContext({spinon:{__internal:api}});
  const run=(code:string)=>runInContext(code,context);
  const notices: boolean[] = [];
  const install = run(readFacade());
  install(run("(class EventTarget {})"), new WeakMap(), (_:object, select:boolean)=>notices.push(select));
  return {run,writes,notices,reject(){reject=true;}};
}

test("한 줄의 범위 교체와 인수 변환은 실제 Chrome에서 기록한 값과 선택을 유지한다",()=>{
  const {run}=fixture();
  const actual=JSON.parse(run("JSON.stringify(("+observeRangeText.toString()+")())"));
  assert.equal(oracle.results.length,51);
  assert.deepEqual(actual.method,oracle.method);
  assert.deepEqual(actual.receiver,oracle.receiver);
  for (const key of ["emptyValue", "sameLine", "cleared"]) assert.deepEqual(actual[key],oracle[key],key);
  assert.equal(actual.results.length,oracle.results.length);
  for (const [i,row] of oracle.results.entries()) assert.deepEqual(actual.results[i],row,row[0]);
});

test("교체 결과와 커서를 한 번만 제출하고 경계 오류나 거절 뒤에는 기존 값을 보존한다",()=>{
  const {run,writes,notices,reject}=fixture();
  run('const x=document.createElement("input");x.value="a💙c";x.setSelectionRange(1,3,"backward");');
  writes.length=0;
  notices.length=0;
  assert.throws(()=>run('x.setRangeText("x",8,7)'),{name:"IndexSizeError"});
  assert.equal(writes.length,0);
  reject();
  assert.throws(()=>run('x.setRangeText("한")'),{name:"InvalidStateError"});
  assert.deepEqual(notices,[]);
  assert.deepEqual(writes,[{type:"setInputValue",node:1,value:"a한c",start:1,end:2}]);
  assert.equal(run('[x.value,x.selectionStart,x.selectionEnd,x.selectionDirection].join()'),"a💙c,1,3,backward");
});

test("값과 선택이 반영된 뒤에만 바뀐 선택을 이벤트 계층에 알린다",()=>{
  const {run,notices}=fixture();
  run('const x=document.createElement("input");x.value="abc";x.value="abc";');
  assert.deepEqual(notices,[false]);
  run('x.setRangeText("XY",0,2,"select");x.setRangeText("감자",0,2,"select");');
  assert.deepEqual(notices,[false,true]);
  run('x.setRangeText("",0,2,"end")');
  assert.deepEqual(notices,[false,true,true]);
});

test("값이나 범위 교체가 한도를 넘으면 제출 전에 거절한다",()=>{
  const {run,writes,notices}=fixture();
  run('const x=document.createElement("input");x.value="a";x.setSelectionRange(0,1,"backward");');
  writes.length=notices.length=0;
  assert.throws(()=>run('x.value="a".repeat(1048577)'),{name:"QuotaExceededError"});
  assert.throws(()=>run('x.setRangeText("a".repeat(1048576),0,0)'),{name:"QuotaExceededError"});
  assert.deepEqual(writes,[]);
  assert.deepEqual(notices,[]);
  assert.equal(run('[x.value,x.selectionStart,x.selectionEnd,x.selectionDirection].join()'),"a,0,1,backward");
});
