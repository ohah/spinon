import assert from "node:assert/strict";
import test from "node:test";
import {readFileSync} from "node:fs";
import {documentContext} from "./attribute-context.ts";
import {observeHtmlAttributes} from "./html-attributes.fixture.mjs";

const oracle = JSON.parse(readFileSync(new URL(
  "../../spec/internal/evidence/r01-html-attributes-2026-12-31/chrome.json", import.meta.url),"utf8"));

test("HTML 속성의 원문과 변환, 오류와 복제를 Chrome과 비교한다", () => {
  const {run} = documentContext();
  const data = JSON.parse(run("JSON.stringify((" + observeHtmlAttributes + ")())"));
  assert.equal(oracle.descriptors.length,41);
  assert.equal(oracle.cases.length,788);
  for (const key of ["descriptors","cases","copies","shadow","buttons"]) {
    assert.equal(data[key].length,oracle[key].length);
    for (const [i,row] of oracle[key].entries()) {
      assert.deepEqual(data[key][i],row,key + " " + row.slice(0,2).join(" / "));
    }
  }
});

test("기존 버튼에서 이름과 비활성 상태를 다시 읽고 직접 쓰기는 거부한다", () => {
  const {run,attrs} = documentContext(undefined,"button");
  attrs.set("name","저장");
  attrs.set("disabled","false");
  assert.equal(run("const b = document.firstChild; b.disabled && b.name"),"저장");
  assert.throws(()=>run("b.disabled = false"),{name:"InvalidCharacterError"});
  assert.throws(()=>run("b.name = '다른 이름'"),{name:"InvalidCharacterError"});
  attrs.delete("disabled");
  attrs.set("name","닫기");
  assert.equal(run("!b.disabled && b.name"),"닫기");
  assert.equal(run("Object.hasOwn(b,'name') || Object.hasOwn(b,'disabled')"),false);
});

test("프로토타입을 바꿔도 다른 종류의 요소에 전용 접근자를 쓸 수 없다", () => {
  for (const [name] of oracle.descriptors) {
    const [tag,key] = name.split(".");
    const {run} = documentContext("urn:test",tag);
    run(`const el = document.createElement("${tag}");
      const d = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(el),"${key}");
      const fake = document.firstChild;
      Object.setPrototypeOf(fake,Object.getPrototypeOf(el));`);
    assert.equal(run("typeof d?.get === 'function' && typeof d?.set === 'function'"),true,name);
    assert.throws(()=>run("d.get.call(fake)"),{name:"TypeError"});
    assert.throws(()=>run("d.set.call(fake,1)"),{name:"TypeError"});
  }
});
