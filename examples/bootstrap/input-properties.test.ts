import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {createContext, runInContext} from "node:vm";
import {readFacade} from "./read-facade.ts";
import {observeInputProperties} from "./input-properties.fixture.mjs";

const oracle = JSON.parse(readFileSync(new URL(
  "../../spec/internal/evidence/u06-input-properties-2026-12-31/chrome.json", import.meta.url), "utf8")).observation;

// 속성의 원문만 저장한다. 프로퍼티의 형식과 변환은 전부 제품 코드에서 계산한다.
function documentContext(namespace = "http://www.w3.org/1999/xhtml") {
  const wrappers = new Map<number, object>();
  const nodes = new Map<number, {name:string, namespace:string, attrs:Map<string, string>}>();
  const attrs = new Map<string, string>();
  nodes.set(1, {name:"input", namespace, attrs});
  const api = {
    getNodeWrapper(id:number) { return wrappers.get(id); },
    registerNodeWrapper(id:number, node:object) { wrappers.set(id, node); return true; },
    unregisterNodeWrapper(id:number) { return wrappers.delete(id); },
    readDocument(kind:number, id:number, index:number, name:string) {
      const field = nodes.get(id)!;
      switch (kind) {
        case 1: return {value:1, text:field.name.toUpperCase()};
        case 4: return {exists:id === 0 && index === 0, value:1};
        case 7: return {exists:field.attrs.has(name), text:field.attrs.get(name)};
        case 8: return {value:nodes.size + 1};
        case 15: return {text:index === 0 ? field.namespace : field.name};
        default: throw Error("예상하지 않은 조회 " + kind);
      }
    },
    commitDocumentBatch(ops:any[]) {
      assert.equal(ops.length, 1);
      const [op] = ops;
      if (op.node === 1) throw Error("렌더러 소유");
      if (op.type === "createElement") {
        nodes.set(op.id, {name:op.name, namespace:op.namespace, attrs:new Map()});
      } else if (op.type === "setAttribute") {
        nodes.get(op.node)!.attrs.set(op.name, op.value);
      } else if (op.type === "removeAttribute") {
        nodes.get(op.node)!.attrs.delete(op.name);
      } else throw Error("예상하지 않은 변경");
    },
  };
  const context = createContext({spinon:{__internal:api}});
  const run = (source:string) => runInContext(source, context);
  run(readFacade());
  return {run, attrs};
}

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
