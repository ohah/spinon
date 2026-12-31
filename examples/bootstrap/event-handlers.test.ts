import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {eventContext} from "./event-context.ts";
import {observeEventHandlers,observeHandlerOrder} from "./event-handlers.fixture.mjs";

const expected = JSON.parse(readFileSync(new URL(
  "../../spec/internal/evidence/j12-event-handlers-2026-12-31/chrome.json",import.meta.url),"utf8"));

test("HTML 요소·문서·전역의 처리기와 수신자, 저장한 값을 Chrome과 비교한다",()=>{
  const {run}=eventContext();
  const data=JSON.parse(run("JSON.stringify(("+observeEventHandlers+")())"));
  for(const key of ["fields","receivers","values"]){
    assert.equal(data[key].length,expected[key].length,key);
    expected[key].forEach((row:unknown,i:number)=>assert.deepEqual(data[key][i],row,key+" "+i));
  }
});

test("함수 교체와 제거 순서, 중첩 호출, 취소와 버블을 Chrome과 비교한다",()=>{
  const {run}=eventContext();
  const data=JSON.parse(run("JSON.stringify(("+observeHandlerOrder+")())"));
  for(const key of ["order","cancelled","nested","changes","clicks"])assert.deepEqual(data[key],expected[key],key);
});

test("위조한 프로토타입은 처리기를 읽거나 설치하지 못한다",()=>{
  const {run}=eventContext("urn:other");
  run("const n=document.firstChild;Object.setPrototypeOf(n,HTMLElement.prototype)");
  assert.throws(()=>run("n.onclick=()=>{}"),{name:"TypeError"});
  assert.throws(()=>run("n.onclick"),{name:"TypeError"});
});

test("공개 메서드나 프로퍼티를 가려도 내부 클릭과 앱의 취소 상태를 전달한다",()=>{
  const {run,activate}=eventContext();
  run(`const el=document.firstChild,log=[];
    el.addEventListener=el.removeEventListener=el.dispatchEvent=()=>{throw Error("가린 메서드")};
    el.onclick=function(e){log.push([this===el,e.isTrusted,e.defaultPrevented]);return false;};
    Object.defineProperty(el,'onclick',{value:()=>log.push("가림")});
    el.click();`);
  activate(1,run("(id,v,h,e)=>log.push([id,e.isTrusted,e.defaultPrevented])"));
  assert.deepEqual(JSON.parse(run("JSON.stringify(log)")),[[true,false,false],[true,true,false],[1,true,true]]);
});

test("일반 리스너의 취소와 처리기 예외가 다음 호출을 막지 않는다",()=>{
  const {run}=eventContext();
  run(`const el=document.firstChild,log=[];
    const c=new AbortController();
    const fn=()=>log.push("함수");
    el.onclick=fn;
    el.addEventListener("click",fn,{signal:c.signal});
    el.addEventListener("click",()=>log.push("끝"));
    c.abort();el.click();
    el.onclick=()=>{throw Error("오류")};el.click();
    el.onclick=null;el.click();`);
  assert.deepEqual(JSON.parse(run("JSON.stringify(log)")),["함수","끝","끝","끝"]);
});
