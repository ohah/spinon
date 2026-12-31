import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {documentContext} from "./attribute-context.ts";
import {observeScriptClicks} from "./script-click.fixture.mjs";

const oracle = JSON.parse(readFileSync(new URL(
  "../../spec/internal/evidence/j12-script-click-2026-12-31/chrome.json",import.meta.url),"utf8"));

function setup(namespace?:string) {
  const {run,install} = documentContext(namespace,"button");
  const script = (name:string)=>{
    const source = readFileSync(new URL("../../native/v8/src/spinon_"+name+".inc",import.meta.url),"utf8").trim();
    assert.ok(source.startsWith('R"SPINONJS(') && source.endsWith(')SPINONJS"'));
    return run(source.slice('R"SPINONJS('.length,-')SPINONJS"'.length));
  };
  const [,activate] = script("abort_facade")(()=>{},script("error_events"),()=>false,install,script("input_events"));
  return {run,activate};
}

test("HTML 클릭의 포인터 필드, 비활성 상태, 재진입과 수신자를 Chrome과 대조한다",()=>{
  const {run} = setup();
  const actual = JSON.parse(run("JSON.stringify((" + observeScriptClicks + ")())"));
  assert.equal(oracle.events.length,9);
  for(const key of ["descriptor","invalid","elements","events","recursion","shadow"]) {
    assert.deepEqual(actual[key],oracle[key],key);
  }
});

test("스크립트와 호스트가 보낸 클릭을 구분하고 재전송 시 신뢰와 앱 호출을 제거한다",()=>{
  const {run,activate} = setup();
  run(`const button=document.firstChild, log=[];
    let last;
    button.addEventListener("click",e=>{
      log.push(["리스너",e.isTrusted,e.target===button,e.eventPhase]);
      last=e;
    });
    button.click();`);
  const handler = run(`(id,value,height,e)=>{
    log.push(["앱",id,e===last,e.isTrusted,e.currentTarget===button]);
  }`);
  activate(1,handler);
  run("button.dispatchEvent(last);button.click()");
  assert.deepEqual(JSON.parse(run("JSON.stringify(log)")),[
    ["리스너",false,true,2],["리스너",true,true,2],["앱",1,true,true,true],
    ["리스너",false,true,2],["리스너",false,true,2],
  ]);
});

test("리스너가 실패한 뒤에도 후속 클릭을 허용한다",()=>{
  const {run} = setup();
  run(`const button=document.firstChild;
    let delivered=0;
    button.addEventListener("click",()=>{throw new Error("클릭 예외")},{once:true});
    button.addEventListener("click",()=>delivered++);
    button.click();button.click();`);
  assert.equal(run("delivered"),2);
});

test("다른 이름공간의 노드에 HTML 프로토타입을 붙여도 클릭을 요청할 수 없다",()=>{
  const {run} = setup("urn:other");
  run("const other=document.firstChild;Object.setPrototypeOf(other,HTMLElement.prototype)");
  assert.equal(run("typeof other.click"),"function");
  assert.throws(()=>run("other.click()"),{name:"TypeError"});
});
