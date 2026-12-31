import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import test from "node:test";
import {createContext, runInContext} from "node:vm";
import {observeElementTypes} from "./element-types.fixture.mjs";
import {readFacade} from "./read-facade.ts";

const html = "http://www.w3.org/1999/xhtml";
const chrome = JSON.parse(readFileSync(new URL(
  "../../spec/internal/evidence/r01-element-types-2026-12-31/chrome.json", import.meta.url), "utf8"));

// 저장하는 것은 노드 종류, 이름과 연결뿐이다. 타입을 고르는 일은 제품의 문서가 담당한다.
function makeDocument(name = "div", namespace = html) {
  type Entry = {name:string, namespace:string, children:number[], parent?:number, text?:boolean};
  const nodes:Entry[] = [
    {name:"#document", namespace:"", children:[1]},
    {name, namespace, children:[], parent:0},
  ];
  const wrappers = new Map<number,object>();
  const api = {
    getNodeWrapper(id:number) { return wrappers.get(id); },
    registerNodeWrapper(id:number, node:object) {
      if (wrappers.has(id)) return false;
      wrappers.set(id,node);
      return true;
    },
    unregisterNodeWrapper(id:number) { return wrappers.delete(id); },
    readDocument(kind:number, id:number, index:number) {
      const node = nodes[id];
      switch (kind) {
        case 1: return {value:node.text ? 3 : 1, text:node.name.toUpperCase()};
        case 2: return {exists:node.parent !== undefined, value:node.parent};
        case 3: return {value:node.children.length};
        case 4: return {exists:index < node.children.length, value:node.children[index]};
        case 8: case 14: return {value:nodes.length};
        case 13: return {text:JSON.stringify([node.name])};
        case 15: return {text:index === 0 ? node.namespace : node.name};
        case 17: assert.equal(index,2); return {exists:false};
        default: throw Error("예상하지 않은 조회 " + kind);
      }
    },
    commitDocumentBatch(ops:any[]) {
      for (const op of ops) {
        if (op.type === "createElement" || op.type === "createText") {
          assert.equal(op.id,nodes.length);
          nodes.push({name:op.name ?? "#text", namespace:op.namespace, children:[], text:op.type === "createText"});
        } else if (op.type === "append") {
          nodes[op.parent].children.push(op.node);
          nodes[op.node].parent = op.parent;
        } else throw Error("예상하지 않은 변경 " + op.type);
      }
    },
  };
  const context = createContext({spinon:{__internal:api}});
  const run = (source:string) => runInContext(source,context);
  run(readFacade());
  return run;
}

test("HTML 태그의 생성, 얕은 복제, 가져오기와 깊은 복제 후 자손을 Chrome과 대조한다", () => {
  const run = makeDocument();
  const result = JSON.parse(run("JSON.stringify((" + observeElementTypes + ")())"));
  assert.equal(chrome.rows.length,10);
  assert.deepEqual(result.rows,chrome.rows);
  assert.deepEqual(result.text,chrome.text);
});

test("기존 노드의 원래 이름공간과 로컬 이름을 읽고 전역 재정의에 영향받지 않는다", () => {
  for (const {tag,name} of chrome.rows) {
    const run = makeDocument(tag);
    assert.equal(run(`const Original = ${name}; globalThis.${name} = null;
      const node = document.firstChild;
      node instanceof Original && node === document.firstChild && node.cloneNode() instanceof Original`),true,tag);
    assert.equal(makeDocument(tag.toUpperCase())("document.firstChild instanceof " + name),false);
    assert.equal(makeDocument(tag,"urn:test")("document.firstChild instanceof HTMLElement"),false);
  }
});

test("일반 속성과 겹치는 태그 이름으로 다른 생성자를 호출하지 않는다", () => {
  const run = makeDocument();
  for (const name of ["constructor","__proto__","toString","custom-card"]) {
    assert.equal(run(`document.createElementNS("${html}","${name}") instanceof HTMLElement`),true);
  }
});
