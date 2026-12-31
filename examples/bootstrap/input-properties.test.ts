import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {documentContext} from "./attribute-context.ts";
import {observeInputProperties} from "./input-properties.fixture.mjs";

const oracle = JSON.parse(readFileSync(new URL(
  "../../spec/internal/evidence/u06-input-properties-2026-12-31/chrome.json", import.meta.url), "utf8")).observation;

test("HTML 공통 속성과 입력 속성을 Chrome의 원문·변환값·오류에 대조한다", () => {
  const {run} = documentContext();
  const result = JSON.parse(run("JSON.stringify((" + observeInputProperties + ")())"));
  assert.equal(oracle.descriptors.length, 29);
  assert.equal(oracle.cases.length, 587);
  assert.deepEqual(result.hierarchy, oracle.hierarchy);
  assert.deepEqual(result.descriptors, oracle.descriptors);
  for (const [i, row] of oracle.cases.entries()) {
    assert.deepEqual(result.cases[i], row, row.slice(0, 2).join(" / "));
  }
  assert.deepEqual(result, oracle);
});

test("렌더러가 갱신한 속성을 기존 참조로 읽되 직접 변경은 거절한다", () => {
  const {run, attrs} = documentContext();
  attrs.set("readonly", "false");
  attrs.set("inputmode", "TEL");
  run("const field = document.firstChild");
  assert.equal(run("field.readOnly && field.inputMode"), "tel");
  assert.throws(() => run("field.readOnly = false"), {name:"InvalidCharacterError"});
  assert.throws(() => run("field.inputMode = 'numeric'"), {name:"InvalidCharacterError"});
  assert.equal(run("field.readOnly && field.inputMode"), "tel");
  attrs.delete("readonly");
  attrs.set("inputmode", "URL");
  assert.equal(run("!field.readOnly && field.inputMode"), "url");
});

test("HTML과 같은 이름이 있는 다른 이름공간에 HTML 프로퍼티를 추가하지 않는다", () => {
  const {run} = documentContext("urn:test");
  run("const field = document.firstChild");
  assert.equal(run("field instanceof Element && !(field instanceof HTMLElement)"), true);
  assert.equal(run("'readOnly' in field || 'inputMode' in field"), false);
  assert.throws(() => run("Object.getOwnPropertyDescriptor(HTMLElement.prototype,'title').get.call(field)"),
    {name:"TypeError"});
});
