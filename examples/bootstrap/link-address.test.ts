import assert from "node:assert/strict";
import test from "node:test";
import {readFileSync} from "node:fs";
import {documentContext} from "./attribute-context.ts";
import {observeLinkAddresses} from "./link-address.fixture.mjs";

const oracle = JSON.parse(readFileSync(new URL(
  "../../spec/internal/evidence/r01-link-address-2026-12-31/chrome.json", import.meta.url),"utf8"));
const source = readFileSync(new URL("../../native/v8/src/spinon_url_facade.inc",import.meta.url),"utf8")
  .trim().slice('R"SPINONJS('.length,-')SPINONJS"'.length);

// 기기에서는 Rust가 담당하는 주소 변환만 Node의 URL로 대체한다.
function transform(request:string) {
  const [field,raw,value] = JSON.parse(request);
  if (field === "params") return JSON.stringify([...new URLSearchParams(raw)]);
  const url = URL.parse(raw,field === "parse" ? value ?? undefined : undefined);
  if (!url) return "null";
  if (field !== "parse") Reflect.set(url,field,value);
  return JSON.stringify([url.href,url.origin,url.protocol,url.username,url.password,url.host,
    url.hostname,url.port,url.pathname,url.search,url.hash]);
}
function setup(name = "a",namespace?:string) {
  const context = documentContext(namespace,name);
  context.run(source)(transform,context.install.addresses);
  return context;
}

test("링크와 이미지 주소의 원문, 각 부분, 복제와 오류를 Chrome과 대조한다", () => {
  const {run} = setup();
  const data = JSON.parse(run("JSON.stringify((" + observeLinkAddresses + ")())"));
  assert.equal(oracle.changes.length,132);
  assert.equal(oracle.addresses.length,34);
  for (const key of ["descriptors","addresses","changes","errors","shadow"]) {
    assert.equal(data[key].length,oracle[key].length);
    for (const [i,row] of oracle[key].entries()) {
      assert.deepEqual(data[key][i],row,key + " " + i);
    }
  }
});

test("렌더러 소유 원본을 보존하고 외부 URL 및 DOM 재정의를 호출하지 않는다", () => {
  const {run,attrs} = setup();
  attrs.set("href","https://A.test:443/x");
  run(`const a = document.firstChild;
    Object.defineProperty(URL.prototype,"href",{get(){throw Error()}});
    URL.parse = () => {throw Error()};
    globalThis.URL = null;`);
  assert.equal(run("String(a)"),"https://a.test/x");
  assert.throws(()=>run("a.hash = 'z'"),{name:"InvalidCharacterError"});
  assert.equal(attrs.get("href"),"https://A.test:443/x");
  attrs.set("href","/next");
  assert.equal(run("a.href"),"/next");
  assert.equal(run("a.search = 'x'; a.href"),"/next");
  attrs.delete("href");
  assert.equal(run("a.protocol"),":");
  assert.equal(run("Reflect.set(a,'origin','fake')"),false);
  assert.equal(run("Object.hasOwn(spinon.__internal,'addresses')"),false);
});

test("프로토타입을 바꾼 다른 이름공간의 노드는 전용 접근자를 호출할 수 없다", () => {
  for (const [tag,key] of [["a","href"],["img","src"]]) {
    const {run} = setup(tag,"urn:test");
    run(`const node = document.firstChild;
      const proto = Object.getPrototypeOf(document.createElement("${tag}"));
      Object.setPrototypeOf(node,proto);`);
    assert.equal(run(`typeof Object.getOwnPropertyDescriptor(proto,"${key}")?.get`),"function");
    assert.throws(()=>run(`node.${key}`),{name:"TypeError"});
    assert.throws(()=>run(`node.${key} = "x"`),{name:"TypeError"});
  }
});
