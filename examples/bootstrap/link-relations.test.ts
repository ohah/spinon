import assert from "node:assert/strict";
import test from "node:test";
import {readFileSync} from "node:fs";
import {addressContext} from "./address-context.ts";
import {observeLinkRelations} from "./link-relations.fixture.mjs";
import {attributes} from "../../packages/renderer/src/document.mjs";

const oracle = JSON.parse(readFileSync(new URL(
  "../../spec/internal/evidence/r01-link-relations-2026-12-31/chrome.json", import.meta.url),"utf8"));

test("링크 관계 목록과 클래스의 변경, 전달과 예외를 Chrome과 대조한다", () => {
  const {run} = addressContext();
  const data = JSON.parse(run("JSON.stringify((" + observeLinkRelations + ")())"));
  assert.equal(oracle.mutations.length,25);
  assert.equal(oracle.supported.length,72);
  assert.equal(oracle.failures.length,12);
  for (const key of ["descriptors","mutations","supported","failures","clone","shadow","forward"]) {
    assert.equal(data[key].length,oracle[key].length);
    for (const [i,row] of oracle[key].entries()) assert.deepEqual(data[key][i],row,key + " " + i);
  }
});

test("보관한 목록은 렌더러 갱신을 읽고 거부된 편집은 두 속성을 보존한다", () => {
  const {run,attrs} = addressContext();
  attrs.set("rel","  first  first ");
  attrs.set("class","marker");
  run("const a = document.firstChild, rel = a.relList");
  assert.equal(run("rel?.length"),1);
  assert.throws(()=>run("rel.add('x','y')"),{name:"InvalidCharacterError"});
  assert.throws(()=>run("a.relList = '새 글'"),{name:"InvalidCharacterError"});
  assert.equal(run("rel.value"),"  first  first ");
  attrs.set("rel","second");
  assert.equal(run("rel === a.relList && rel[0]"),"second");
  attrs.delete("rel");
  assert.equal(run("rel.length"),0);
  assert.equal(run("a.classList.value"),"marker");
});

test("관계 목록과 본문의 전용 접근자는 위조한 프로토타입을 거부한다", () => {
  const {run} = addressContext("a","urn:other");
  run("const other = document.firstChild; Object.setPrototypeOf(other, HTMLAnchorElement.prototype)");
  for (const key of ["relList","text"]) {
    assert.equal(run(`typeof Object.getOwnPropertyDescriptor(HTMLAnchorElement.prototype,"${key}")?.get`),"function");
    assert.throws(()=>run("other."+key),{name:"TypeError"});
    assert.throws(()=>run("other."+key+" = 'x'"),{name:"TypeError"});
  }
});

test("문서 어댑터는 링크에 문자열 rel만 허용한다", () => {
  assert.equal(attributes("a",{rel:" opener  opener "}).attrs.get("rel")," opener  opener ");
  assert.throws(()=>attributes("a",{rel:true}),TypeError);
  assert.throws(()=>attributes("div",{rel:"x"}),TypeError);
  assert.throws(()=>attributes("a",{relList:"x"}),TypeError);
  assert.throws(()=>attributes("a",{text:"x"}),TypeError);
});
