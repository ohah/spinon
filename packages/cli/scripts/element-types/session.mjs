import {createPublisher} from "../../../renderer/src/document.mjs";
import {observeElementTypes} from "../../../../examples/bootstrap/element-types.fixture.mjs";
import raw from "../../../../spec/internal/evidence/r01-element-types-2026-12-31/chrome.json" with {type:"text"};

function check(value, expected, label) {
  if (JSON.stringify(value) !== JSON.stringify(expected)) {
    throw Error(label + " 값이 다릅니다. " + JSON.stringify(value) + " / " + JSON.stringify(expected));
  }
}

const oracle = JSON.parse(raw);
const actual = observeElementTypes();
check(actual.text, oracle.text, "텍스트");
check(actual.rows.length, 10, "관찰한 타입 수");
for (const [i,row] of actual.rows.entries()) {
  const expected = oracle.rows[i];
  check(Object.keys(row).sort(), Object.keys(expected).sort(), row.tag);
  for (const key of Object.keys(expected)) check(row[key],expected[key],row.tag + "." + key);
}

// 문서에 직접 만든 노드와 달리 렌더러가 만든 노드는 첫 조회 때 객체를 얻는다.
const element = (type,...children) => ({type,children,attrs:new Map()});
const root = element("div", element("span"), element("p"), element("button"), element("a"),
  element("ul",element("li")), element("input"), element("img"));
const publisher = createPublisher(spinon,0);
publisher.container.children.push(root);
publisher.publish();
publisher.check();
const original = document.firstChild;
const copy = original.cloneNode(true);
for (const row of oracle.rows.filter(r => r.tag !== "style")) {
  const lookup = node => row.tag === "div" ? node : node.querySelector(row.tag);
  const current = lookup(original);
  const clone = lookup(copy);
  const type = globalThis[row.name];
  check(current instanceof type && clone instanceof type, true, row.name);
  check(current === lookup(original) && current !== clone, true, row.tag + " 참조");
}
