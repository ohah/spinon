import { test } from "node:test";
import { Assert } from "node:assert";
import { runInNewContext } from "node:vm";
import { readFacade } from "./read-facade.ts";

// 별도 VM에서 생성된 배열과 객체는 다른 프로토타입을 쓰지만 원소와 속성은 엄격히 비교한다.
const assert = new Assert({ strict: true, skipPrototype: true });

// 읽기 전용 원본에 대해 façade가 보내는 변경 묶음을 기록한다. 실제 반영은 모바일 V8에서 확인한다.
function fixture(values: string[], depth = 1, attribute?: string, key = "title", foreign = 0) {
  let reservations = 0, reject = false;
  const wrappers = new Map<number, object>();
  const batches: unknown[][] = [];
  const host = {
    __internal: {
      getNodeWrapper(id: number) { return wrappers.get(id); },
      registerNodeWrapper(id: number, value: object) {
        if (wrappers.has(id)) return false;
        wrappers.set(id, value);
        return true;
      },
      unregisterNodeWrapper(id: number, value: object) {
        assert.strictEqual(wrappers.get(id), value);
        return wrappers.delete(id);
      },
      readDocument(kind: number, id: number, index: number, name: string) {
        const count = id < depth ? 1 : id === depth ? values.length : 0;
        const value = (n: number, exists = true) => ({ exists, value: n });
        switch (kind) {
          case 1: return id <= depth ? { value: 1, text: "DIV" } : { value: 3, text: "#text" };
          case 2: return value(Math.min(depth, id - 1));
          case 3: return value(count);
          case 4: return value(id + index + 1, index < count);
          case 5: return value(id + 1, id > depth && id < depth + values.length);
          case 6: return { text: values[id - depth - 1] };
          case 7: return { exists: attribute !== undefined && name === key, text: attribute };
          case 8: return value(100000 + reservations++);
          case 13: return { text: JSON.stringify(attribute === undefined ? ["div"] : ["div", key]) };
          case 14: return value(200000);
          case 15: {
            if (id > depth || ![0,1].includes(index)) throw Error("요소 이름 조회 오류");
            const fields = id === foreign ? ["urn:한글", "mixedCase"] : ["http://www.w3.org/1999/xhtml", "div"];
            return { exists: true, text: fields[index] };
          }
          default: throw Error("허용하지 않은 문서 조회");
        }
      },
      commitDocumentBatch(ops: unknown[]) {
        batches.push(ops);
        if (reject) throw Error("묶음 거부");
      },
    },
  };
  const context = { spinon: host } as { spinon: typeof host; document: Document };
  runInNewContext(readFacade(), context);
  const root = context.document.documentElement;
  return { root, wrappers, batches, document: context.document, reserved: () => reservations, reject: () => { reject = true; } };
}

test("이전 노드의 제거를 새 노드 삽입과 함께 한 번만 요청한다", () => {
  const f = fixture(["A", "B"]);
  const a = f.root.firstChild!, b = f.root.lastChild!;
  assert.strictEqual(f.root.replaceChild(a, a), a);
  assert.throws(() => f.root.replaceChild(f.root, b));
  assert.strictEqual(f.batches.length, 0);
  f.reject();
  assert.throws(() => f.root.replaceChild(b, a), /묶음 거부/);
  assert.deepStrictEqual(f.batches, [[
    { type: "insertBefore", parent: 1, node: 3, before: 2 },
    { type: "remove", parent: 1, node: 2 },
  ]]);
});

test("분할의 범위 오류는 ID를 예약하지 않으며 변경 거절 시 새 객체 등록을 되돌린다", () => {
  const f = fixture(["앞뒤", "끝"]);
  const original = f.root.firstChild as Text;
  assert.throws(() => original.splitText(3));
  assert.strictEqual(f.reserved(), 0);
  f.reject();
  assert.throws(() => original.splitText(1), /묶음 거부/);
  assert.strictEqual(f.reserved(), 1);
  assert.strictEqual(f.wrappers.size, 2);
  assert.strictEqual(f.wrappers.get(2), original);
  assert.deepStrictEqual(f.batches, [[
    { type: "setText", node: 2, data: "앞" },
    { type: "createText", id: 100000, data: "뒤" },
    { type: "insertBefore", node: 100000, parent: 1, before: 3 },
  ]]);
});

test("병합은 깊이 16384에서도 재귀 호출과 중간 객체 등록 없이 동작한다", () => {
  const depth = 16384;
  const f = fixture(["", "A", "", "B"], depth);
  f.root.normalize();
  assert.strictEqual(f.wrappers.size, 1);
  assert.deepStrictEqual(f.batches, [[
    { type: "remove", parent: depth, node: depth + 1 },
    { type: "remove", parent: depth, node: depth + 3 },
    { type: "remove", parent: depth, node: depth + 4 },
    { type: "setText", node: depth + 2, data: "AB" },
  ]]);
});

test("병합 256건은 한 번에 제출하고 257건이면 처음부터 제출하지 않는다", () => {
  const f = fixture(Array(256).fill("x"));
  f.root.normalize();
  assert.strictEqual(f.batches.length, 1);
  assert.strictEqual(f.batches[0].length, 256);
  for (const data of [Array(257).fill("x"), Array(257).fill(""), ["x".repeat(1048576), "y"]]) {
    const tooMany = fixture(data);
    assert.throws(() => tooMany.root.normalize(), /한도/);
    assert.strictEqual(tooMany.batches.length, 0);
    assert.strictEqual(tooMany.reserved(), 0);
  }
});

test("문자열 한도와 부분 변경은 치환 뒤 UTF-16 단위 수로 검사한다", () => {
  const data = "x".repeat(1048576);
  const f = fixture([data]);
  const text = f.root.firstChild as Text;
  assert.throws(() => text.appendData("x"), /한도/);
  assert.throws(() => text.insertData(1, "🌐"), /한도/);
  assert.throws(() => text.replaceData(0, 1, "🌐"), /한도/);
  assert.strictEqual(f.batches.length, 0);
  text.replaceData(1048574, 2, "🌐");
  assert.deepStrictEqual(f.batches, [[{ type: "setText", node: 2, data: data.slice(2) + "🌐" }]]);
});

test("복제는 깊이 128과 256연산 경계까지 단일 묶음으로 연결한다", () => {
  const f = fixture(Array(127).fill("안"), 1, "");
  const copy = f.root.cloneNode(true);
  assert.strictEqual(f.batches.length, 1);
  assert.strictEqual(f.batches[0].length, 256);
  assert.deepStrictEqual(f.batches[0][1], { type: "setAttribute", node: 200000, name: "title", value: "" });
  assert.deepStrictEqual(f.batches[0].at(-1), { type: "append", node: 200127, parent: 200000 });
  assert.strictEqual(f.wrappers.get(200000), copy);
  assert.strictEqual(f.wrappers.size, 2);
  const deep = fixture([], 128);
  deep.root.cloneNode(true);
  assert.strictEqual(deep.batches[0].length, 255);
  assert.deepStrictEqual(deep.batches[0].at(-1), { type: "append", node: 200127, parent: 200126 });
  const shallow = fixture([], 16384);
  shallow.root.cloneNode();
  assert.strictEqual(shallow.batches[0].length, 1);
});

test("복제 한도 초과는 변경·번호 예약·wrapper 생성을 남기지 않는다", () => {
  for (const f of [fixture([], 16384), fixture(Array(128).fill("")), fixture([], 86, "x")]) {
    assert.throws(() => f.root.cloneNode(true));
    assert.strictEqual(f.batches.length, 0);
    assert.strictEqual(f.reserved(), 0);
    assert.strictEqual(f.wrappers.size, 1);
  }
  const length = 1048576 - "http://www.w3.org/1999/xhtml".length - "div".length - "title".length;
  const data = "a".repeat(length);
  const exact = fixture([data], 1, "");
  exact.root.cloneNode(true);
  assert.strictEqual(exact.batches[0].length, 4);
  const over = fixture([data], 1, "1");
  assert.throws(() => over.root.cloneNode(true));
  assert.strictEqual(over.batches.length, 0);
  assert.strictEqual(over.wrappers.size, 1);
});

test("전체 문서, 등록 충돌과 거부된 사본은 이전 등록을 유지한다", () => {
  const f = fixture(["🌐"]);
  assert.throws(() => f.document.cloneNode(true), /앱 문서/);
  const prior = {};
  f.wrappers.set(200000, prior);
  assert.throws(() => f.root.cloneNode(true));
  assert.strictEqual(f.wrappers.get(200000), prior);
  assert.strictEqual(f.batches.length, 0);
  f.wrappers.delete(200000);
  f.reject();
  assert.throws(() => f.root.cloneNode(true), /묶음 거부/);
  assert.strictEqual(f.batches.length, 1);
  assert.strictEqual(f.wrappers.size, 1);
  assert.strictEqual(f.wrappers.get(1), f.root);
  assert.strictEqual(f.reserved(), 0);
});

test("문자열마다 연속 번호 하나를 쓰고 이동 대상과 겹치는 기준 형제를 건너뛴다", () => {
  const f = fixture(["A", "B", "C", "D"]);
  const [a, b, c] = Array.from(f.root.childNodes);
  a.after("첫", c, b, "", c);
  assert.deepStrictEqual(f.batches, [[
    { type: "createText", id: 200000, data: "첫" },
    { type: "insertBefore", node: 200000, parent: 1, before: 5 },
    { type: "insertBefore", node: 3, parent: 1, before: 5 },
    { type: "createText", id: 200001, data: "" },
    { type: "insertBefore", node: 200001, parent: 1, before: 5 },
    { type: "insertBefore", node: 4, parent: 1, before: 5 },
  ]]);
  assert.strictEqual(f.reserved(), 0);
  assert.strictEqual(f.wrappers.size, 5);
});

test("재사용하는 자식은 교체 시 먼저 제거하지 않고 변환 오류와 순환은 제출하지 않는다", () => {
  const f = fixture(["A", "B"]);
  const a = f.root.firstChild!, b = f.root.lastChild!;
  assert.throws(() => f.root.replaceChildren(a, f.root));
  assert.throws(() => b.replaceWith(a, Symbol() as never));
  f.root.prepend();
  assert.strictEqual(f.batches.length, 0);
  f.reject();
  assert.throws(() => f.root.replaceChildren(b, "!", b), /묶음 거부/);
  assert.deepStrictEqual(f.batches, [[
    { type: "remove", parent: 1, node: 2 },
    { type: "createText", id: 200000, data: "!" },
    { type: "append", parent: 1, node: 200000 },
    { type: "append", parent: 1, node: 3 },
  ]]);
  assert.strictEqual(f.reserved(), 0);
  assert.strictEqual(f.wrappers.size, 3);
});

test("교체에서 제거 연산과 생성·연결의 합계를 제한하고 실패 후에도 번호를 예약하지 않는다", () => {
  const f = fixture(Array(254).fill("a"));
  assert.throws(() => f.root.replaceChildren("a", "b"));
  assert.throws(() => f.root.prepend("a".repeat(1048576), "b"));
  assert.throws(() => f.root.append(...Array(129).fill("")));
  assert.strictEqual(f.batches.length, 0);
  f.root.replaceChildren("교체");
  f.root.append(...Array(128).fill(""));
  assert.deepStrictEqual(f.batches.map(b => b.length), [256, 256]);
  assert.strictEqual(f.reserved(), 0);
  assert.strictEqual(f.wrappers.size, 1);
});

test("단일 루트 문서의 삽입과 자기 교체, 빈 호출 처리 방식을 구별한다", () => {
  const f = fixture(["A"]);
  const root = f.root;
  assert.throws(() => f.document.append(root));
  assert.throws(() => f.document.prepend(f.root.firstChild!));
  assert.throws(() => f.document.replaceChildren(root));
  assert.throws(() => root.before(root));
  assert.throws(() => root.after(root));
  assert.strictEqual(f.batches.length, 0);
  f.document.replaceChildren();
  assert.deepStrictEqual(f.batches, [[{ type: "remove", parent: 0, node: 1 }]]);
});

test("속성 이름 목록과 force의 생략, 기존 값 보존 및 실패 시 재조회", () => {
  const absent = fixture([]);
  const el = absent.root;
  assert.strictEqual(el.hasAttributes(), false);
  assert.deepStrictEqual(el.getAttributeNames(), []);
  assert.strictEqual(el.toggleAttribute("TITLE", false), false);
  assert.deepStrictEqual(absent.batches, []);
  assert.strictEqual(el.toggleAttribute("TITLE", undefined), true);
  assert.deepStrictEqual(absent.batches, [[{type:"setAttribute",node:1,name:"title",value:""}]]);
  const present = fixture([], 1, "보존");
  const item = present.root;
  assert.strictEqual(item.hasAttributes(), true);
  item.getAttributeNames().pop();
  assert.deepStrictEqual(item.getAttributeNames(), ["title"]);
  assert.strictEqual(item.toggleAttribute("title", true), true);
  assert.deepStrictEqual(present.batches, []);
  present.reject();
  assert.throws(() => item.toggleAttribute("TITLE"), /묶음 거부/);
  assert.deepStrictEqual(present.batches, [[{type:"removeAttribute",node:1,name:"title"}]]);
  assert.strictEqual(item.getAttribute("title"), "보존");
  assert.deepStrictEqual(item.getAttributeNames(), ["title"]);
});

test("dataset은 같은 객체에서 호스트의 속성을 읽고 대입과 삭제만 전달한다", () => {
  const f = fixture([]);
  const element = f.root as HTMLElement;
  const map = element.dataset;
  assert.strictEqual(map, element.dataset);
  assert.strictEqual(Object.prototype.toString.call(map), "[object DOMStringMap]");
  assert.deepStrictEqual(Object.keys(map), []);
  map.keyID = "문자";
  assert.deepStrictEqual(f.batches, [[{type:"setAttribute",node:1,name:"data-key-i-d",value:"문자"}]]);
  assert.throws(() => { map["x-y"] = "오류"; });
  assert.strictEqual(Reflect.defineProperty(map, "pin", {value:"거부", configurable:false}), false);
  assert.strictEqual(f.batches.length, 1);
  f.reject();
  assert.throws(() => { map.value = "쓰기"; }, /묶음 거부/);
  assert.strictEqual(map.value, undefined);
  const stored = fixture([],1,"저장","data-title");
  const tracked = (stored.root as HTMLElement).dataset;
  assert.deepStrictEqual(Object.keys(tracked), ["title"]);
  assert.strictEqual(tracked.title, "저장");
  assert.strictEqual(delete tracked.title, true);
  assert.deepStrictEqual(stored.batches, [[{type:"removeAttribute",node:1,name:"data-title"}]]);
});

test("요소 안팎의 편집은 문서 구조와 변경 한도를 먼저 확인한다", () => {
  const f = fixture(["기존"]);
  const root = f.root;
  assert.throws(() => root.insertAdjacentText("beforebegin", "밖"));
  assert.throws(() => root.insertAdjacentElement("afterend", root));
  assert.throws(() => root.insertAdjacentElement("beforeend", root));
  assert.throws(() => root.insertAdjacentText("afterbegin", "a".repeat(1048577)));
  assert.strictEqual(f.batches.length, 0);
  assert.strictEqual(f.reserved(), 0);
  assert.strictEqual(root.insertAdjacentText("afterbegin", ""), undefined);
  assert.deepStrictEqual(f.batches, [[
    { type: "createText", id: 200000, data: "" },
    { type: "insertBefore", parent: 1, node: 200000, before: 2 },
  ]]);
  assert.strictEqual(root.firstChild!.nodeValue, "기존");
});

test("상대 위치 삽입 거부 시 텍스트와 이동 요청을 재시도하지 않는다", () => {
  const f = fixture(["기존"], 2);
  const root = f.root, child = root.firstElementChild!;
  f.reject();
  assert.throws(() => root.insertAdjacentElement("beforeend", child), /묶음 거부/);
  assert.throws(() => child.insertAdjacentText("afterend", "뒤"), /묶음 거부/);
  assert.deepStrictEqual(f.batches, [
    [{ type: "append", parent: 1, node: 2 }],
    [{ type: "createText", id: 200000, data: "뒤" }, { type: "append", parent: 1, node: 200000 }],
  ]);
  assert.strictEqual(child.parentNode, root);
  assert.strictEqual(f.reserved(), 0);
});

test("깊은 태그와 클래스 검색은 결과를 꺼낼 때만 자손 래퍼를 등록한다", () => {
  const f = fixture(["글자"], 12000, "green blue green", "class");
  const tags = f.root.getElementsByTagName("diV");
  const selected = f.root.getElementsByClassName("blue green");
  assert.strictEqual(tags.length, 11999);
  assert.strictEqual(selected.length, 11999);
  assert.strictEqual(f.document.getElementsByTagName("*").length, 12000);
  assert.strictEqual(f.root.getElementsByClassName("red").length, 0);
  assert.strictEqual(tags.namedItem("없는 ID"), null);
  assert.strictEqual(f.document.getElementById("없는 ID"), null);
  assert.strictEqual(f.wrappers.size, 1);
  assert.strictEqual(selected.item(11998), tags[11998]);
  assert.strictEqual(f.wrappers.size, 2);
  assert.strictEqual(f.batches.length, 0);
  assert.strictEqual(f.reserved(), 0);
});

test("같은 기준의 태그·클래스·직계 목록은 서로 다른 검색과 소유자를 분리한다", () => {
  const f = fixture(["A"], 3, "div", "class");
  const source = f.root;
  const tags = source.getElementsByTagName("div");
  const classes = source.getElementsByClassName("div");
  assert.notStrictEqual(tags, classes);
  assert.notStrictEqual(tags, source.getElementsByTagName("DIV"));
  assert.notStrictEqual(tags, source.children);
  assert.strictEqual(source.children.length, 1);
  assert.strictEqual(tags.length, 2);
  assert.strictEqual(classes.length, 2);
  assert.strictEqual(source.getElementsByClassName("div"), classes);
  assert.strictEqual(source.getElementsByTagName("div"), tags);
  assert.notStrictEqual(tags.item(0)!.getElementsByTagName("div"), tags);
  assert.strictEqual(tags.item(0)!.getElementsByTagName("div")[0], classes.item(1));
  assert.strictEqual(f.batches.length, 0);
});

test("가져온 사본의 연산과 등록은 한도와 제출 실패를 지킨다", () => {
  const small = fixture(["서울"]);
  const copy = small.document.importNode(small.root!, true);
  assert.notStrictEqual(copy, small.root);
  assert.deepStrictEqual(small.batches.map(ops => ops.length), [3]);
  const over = fixture(Array(128).fill("가"));
  assert.throws(() => over.document.importNode(over.root!, true));
  assert.strictEqual(over.batches.length, 0);
  assert.strictEqual(over.wrappers.has(200000), false);
  const refused = fixture(["서울"]);
  refused.reject();
  assert.throws(() => refused.document.importNode(refused.root!, true), /묶음 거부/);
  assert.strictEqual(refused.wrappers.has(200000), false);
});

test("기존 자식 인수는 새 번호 없이 한 번 제거하며 제출 거부 때 원본 객체를 유지한다", () => {
  const f = fixture(["가"]);
  const child = f.root.firstChild!;
  f.reject();
  assert.throws(() => f.document.adoptNode(child), /묶음 거부/);
  assert.deepStrictEqual(f.batches, [[{ type: "remove", parent: 1, node: 2 }]]);
  assert.strictEqual(f.reserved(), 0);
  assert.strictEqual(f.root.firstChild, child);
  assert.throws(() => f.document.adoptNode(f.document));
  assert.strictEqual(f.batches.length, 1);
});

test("문서의 name 목록은 같은 이름의 태그와 분리하고 결과를 꺼낼 때만 래퍼를 만든다", () => {
  const f = fixture(["본문"], 12000, "div", "name");
  const list = f.document.getElementsByName("div");
  assert.strictEqual(list.length, 12000);
  assert.strictEqual(f.document.getElementsByName("Div").length, 0);
  assert.strictEqual(f.document.getElementsByName("div"), list);
  assert.notStrictEqual(list, f.document.getElementsByTagName("div"));
  assert.notStrictEqual(list, f.document.getElementsByClassName("div"));
  assert.notStrictEqual(list, f.document.childNodes);
  assert.strictEqual(list.item(12000), null);
  assert.strictEqual(list[12000], undefined);
  assert.strictEqual(f.wrappers.size, 1);
  const last = list[11999];
  assert.strictEqual(last, list.item(11999));
  assert.strictEqual(f.wrappers.size, 2);
  assert.strictEqual(list[0], f.root);
  assert.strictEqual(f.batches.length, 0);
  assert.strictEqual(f.reserved(), 0);
  assert.strictEqual(fixture([], 1, "", "name").document.getElementsByName("").length, 1);
  assert.strictEqual(fixture([], 1, "", "other").document.getElementsByName("").length, 0);
});

test("접근성 속성은 호스트에서 읽고 제출 실패 뒤에 임의의 값을 남기지 않는다", () => {
  const f = fixture([], 1, "기존", "aria-label");
  const { root } = f;
  assert.strictEqual(root.ariaLabel, "기존");
  f.reject();
  assert.throws(() => { root.ariaLabel = "이름"; }, /묶음 거부/);
  assert.throws(() => { root.ariaLabel = null; }, /묶음 거부/);
  assert.throws(() => { root.role = "link"; }, /묶음 거부/);
  assert.strictEqual(root.ariaLabel, "기존");
  assert.strictEqual(root.role, null);
  assert.strictEqual(Object.hasOwn(root, "ariaLabel"), false);
  assert.deepStrictEqual(f.batches, [
    [{ type: "setAttribute", node: 1, name: "aria-label", value: "이름" }],
    [{ type: "removeAttribute", node: 1, name: "aria-label" }],
    [{ type: "setAttribute", node: 1, name: "role", value: "link" }],
  ]);
  assert.strictEqual(f.reserved(), 0);
});

test("이름공간 검색은 요소의 저장된 이름을 그대로 읽고 필요한 래퍼만 생성한다", () => {
  const f = fixture(["끝"], 12000, undefined, "title", 9000);
  const list = f.document.getElementsByTagNameNS("*", "*");
  assert.strictEqual(list.length, 12000);
  assert.strictEqual(f.root.getElementsByTagNameNS("http://www.w3.org/1999/xhtml", "div").length, 11998);
  assert.strictEqual(f.root.getElementsByTagNameNS("urn:한글", "mixedcase").length, 0);
  assert.strictEqual(f.wrappers.size, 1);
  const found = f.root.getElementsByTagNameNS("urn:한글", "mixedCase");
  assert.strictEqual(found.length, 1);
  assert.strictEqual(found[0].namespaceURI, "urn:한글");
  assert.strictEqual(found[0].localName, "mixedCase");
  assert.strictEqual(found[0].prefix, null);
  for (const field of ["localName", "namespaceURI", "prefix"]) {
    const descriptor = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(found[0]), field)!;
    assert.strictEqual(descriptor.enumerable, true);
    assert.strictEqual(descriptor.set, undefined);
  }
  assert.strictEqual(f.wrappers.size, 2);
  assert.strictEqual(f.reserved(), 0);
  assert.deepStrictEqual(f.batches, []);
});

test("이름공간 없는 속성의 조회와 제거에서 대소문자를 접지 않는다", () => {
  const f = fixture([], 1, "", "mixedCase");
  const el = f.root;
  assert.strictEqual(el.getAttributeNS(null, "mixedCase"), "");
  assert.strictEqual(el.hasAttributeNS("", "mixedCase"), true);
  for (const [ns, name] of [[null, "mixedcase"], ["*", "mixedCase"], ["urn:x", "mixedCase"]] as const) {
    assert.strictEqual(el.getAttributeNS(ns, name), null);
    assert.strictEqual(el.hasAttributeNS(ns, name), false);
    el.removeAttributeNS(ns, name);
  }
  assert.deepStrictEqual(f.batches, []);
  el.removeAttributeNS("", "mixedCase");
  assert.deepStrictEqual(f.batches, [[{ type: "removeAttribute", node: 1, name: "mixedCase" }]]);
  assert.strictEqual(f.reserved(), 0);
});

test("이름공간 조회의 변환과 거절이 다른 이름의 삭제로 이어지지 않는다", () => {
  const f = fixture([], 1, "보존");
  const el = f.root;
  let count = 0;
  const name = { toString() { count++; return "title"; } } as unknown as string;
  assert.throws(() => el.removeAttributeNS.call({}, null, name), { name: "TypeError" });
  assert.throws(() => el.removeAttributeNS(Symbol() as unknown as string, name), { name: "TypeError" });
  assert.strictEqual(count, 0);
  el.removeAttributeNS("urn:x", name);
  assert.strictEqual(count, 1);
  assert.deepStrictEqual(f.batches, []);
  f.reject();
  assert.throws(() => el.removeAttributeNS(null, name), /묶음 거부/);
  assert.strictEqual(el.getAttributeNS("", "title"), "보존");
  assert.deepStrictEqual(f.batches, [[{ type: "removeAttribute", node: 1, name: "title" }]]);
});

test("이름공간 조회는 호스트에서 허용하지 않는 이름과 정확히 1,024단위인 이름을 구분한다", () => {
  const rejects = [
    "", "\0", " ", "\t", "\n", "\f", "\r", "\ud800", "\udfff", "가".repeat(1025),
  ];
  for (const name of rejects) {
    const f = fixture([], 1, "읽으면 안 됨", name);
    assert.strictEqual(f.root.getAttributeNS(null, name), null);
    assert.strictEqual(f.root.hasAttributeNS("", name), false);
    f.root.removeAttributeNS("", name);
    assert.deepStrictEqual(f.batches, []);
  }
  const accepted = [
    "\v", "\u0085", "\u00a0", "\u1680", "\u200a", "\u2028", "\u2029", "\u202f", "\u205f", "\u3000",
    "t\u200bt", "t\ufefft", "가".repeat(1022) + "😀",
  ];
  for (const name of accepted) {
    const f = fixture([], 1, "원본", name);
    assert.strictEqual(f.root.getAttribute(name), "원본");
    assert.strictEqual(f.root.getAttributeNS("", name), "원본");
    assert.strictEqual(f.root.hasAttributeNS(null, name), true);
    f.root.removeAttributeNS(null, name);
    assert.deepStrictEqual(f.batches, [[{ type: "removeAttribute", node: 1, name }]]);
  }
});

test("기존 속성은 생성 문법과 무관하게 조회하고 없는 이름에는 삭제 요청을 보내지 않는다", () => {
  for (const key of ["a/b", "a=b", "a>b"]) {
    const f = fixture([], 1, "원본", key);
    const el = f.root;
    assert.strictEqual(el.getAttribute(key), "원본");
    assert.strictEqual(el.hasAttribute(key), true);
    assert.throws(() => el.setAttribute(key, "변경"), { name: "InvalidCharacterError" });
    assert.throws(() => el.toggleAttribute(key), { name: "InvalidCharacterError" });
    el.removeAttribute("없는 이름");
    el.removeAttribute("없는키");
    assert.deepStrictEqual(f.batches, []);
    el.removeAttribute(key);
    assert.deepStrictEqual(f.batches, [[{ type: "removeAttribute", node: 1, name: key }]]);
  }
});

test("HTML 이름공간 생성은 접두사와 지원 밖의 입력을 커밋 전에 거절한다", () => {
  const f = fixture([]);
  const html = "http://www.w3.org/1999/xhtml";
  const create = (ns: string | null, name: string, options?: ElementCreationOptions) =>
    f.document.createElementNS(ns, name, options);
  for (const ns of [null, "", "urn:foreign", "http://www.w3.org/2000/svg"]) {
    assert.throws(() => create(ns, "div"), { name: "NotSupportedError", code: 9 });
  }
  for (const name of ["ns:button", "a".repeat(1025), "a\u00a0", "\ud800"]) {
    assert.throws(() => create(html, name), { name: "NotSupportedError" });
  }
  assert.throws(() => create(html, "button", { is: "custom-name" }), { name: "NotSupportedError" });
  assert.throws(() => create(null, "p:"), { name: "InvalidCharacterError" });
  assert.throws(() => create("", "p:a"), { name: "NamespaceError" });
  assert.throws(() => create(html, "xml:a"), { name: "NamespaceError" });
  assert.throws(() => create(html, "xmlns"), { name: "NamespaceError" });
  assert.strictEqual(f.reserved(), 0);
  assert.strictEqual(f.batches.length, 0);
  assert.strictEqual(f.wrappers.size, 1);
  const name = "A".repeat(1022) + "💙";
  const made = create(html, name);
  assert.strictEqual(f.wrappers.get(100000), made);
  assert.deepStrictEqual(f.batches[0], [{ type: "createElement", id: 100000, namespace: html, name }]);
  f.reject();
  assert.throws(() => create(html, "DiV"), { name: "InvalidCharacterError" });
  assert.strictEqual(f.wrappers.has(100001), false);
  assert.strictEqual(f.wrappers.get(100000), made);
});

test("이름공간 조회는 문서 연결과 실제 부모를 읽고 공개 필드를 신뢰하지 않는다", () => {
  const f = fixture(["글"], 2, undefined, "title", 2);
  const parent = f.root.firstChild as Element;
  const text = parent.firstChild!;
  for (const [node, key] of [[f.document, "documentElement"], [text, "parentNode"],
    [parent, "namespaceURI"], [parent, "prefix"], [parent, "localName"]] as const) {
    Object.defineProperty(node, key, { get() { throw Error("공개 필드 접근"); } });
  }
  assert.strictEqual(f.document.lookupNamespaceURI(null), "http://www.w3.org/1999/xhtml");
  assert.strictEqual(text.lookupNamespaceURI(null), "urn:한글");
  assert.strictEqual(text.isDefaultNamespace("urn:한글"), true);
  assert.strictEqual(parent.lookupPrefix("urn:한글"), null);
  assert.strictEqual(f.root.getElementsByTagName("mixedCase")[0], parent);
  assert.strictEqual(f.root.getElementsByTagName("mixedcase").length, 0);
  assert.strictEqual(f.batches.length, 0);
});

test("일반 생성은 이름의 ASCII 대문자만 접고 길이와 문자 경계에서 등록을 남기지 않는다", () => {
  const f = fixture([]);
  const create = (name: string) => f.document.createElement(name);
  for (const name of ["a".repeat(1025), "", ".", "a/", "1", "a ", "a>", "한?", "a\0", "_a\n"]) {
    assert.throws(() => create(name), { name: "InvalidCharacterError" });
  }
  for (const name of ["a\ud800", "a\u3000", "\u00a0b", "a\v", "a\u0085"]) {
    assert.throws(() => create(name), { name: "NotSupportedError" });
  }
  assert.strictEqual(f.reserved(), 0);
  assert.strictEqual(f.wrappers.size, 1);
  const name = "한A".repeat(511) + "💙";
  const made = create(name);
  create(":ÁB");
  create("A:!");
  assert.deepStrictEqual(f.batches.map(batch => (batch[0] as {name: string}).name),
    ["한a".repeat(511) + "💙", ":Áb", "a:!"]);
  f.reject();
  assert.throws(() => create("글A"), { name: "InvalidCharacterError" });
  assert.strictEqual(f.wrappers.has(100003), false);
  assert.strictEqual(f.wrappers.get(100000), made);
});

test("생성 옵션의 변환은 이름 검증보다 먼저 끝나며 미지원 요청은 노드 번호를 얻지 않는다", () => {
  const f = fixture([]);
  const proto = Object.getPrototypeOf(Object.getPrototypeOf(f.document));
  const descriptor = Object.getOwnPropertyDescriptor(proto, "createElement")!;
  assert.deepStrictEqual([descriptor.value.name, descriptor.value.length, descriptor.writable,
    descriptor.enumerable, descriptor.configurable], ["createElement", 1, true, true, true]);
  const create = f.document.createElement.bind(f.document) as (name: unknown, options: unknown) => Element;
  const trace: string[] = [];
  const options = {
    get customElementRegistry() { trace.push("레지스트리"); return undefined; },
    get is() { trace.push("종류"); return { toString() { trace.push("문자열"); return "custom-name"; } }; },
  };
  const name = { toString() { trace.push("이름"); return "BUTTON"; } };
  assert.throws(() => create(name, options), { name: "NotSupportedError" });
  assert.deepStrictEqual(trace, ["이름", "레지스트리", "종류", "문자열"]);
  assert.throws(() => create("?", options), { name: "InvalidCharacterError" });
  assert.throws(() => create("button", { is: null }), { name: "NotSupportedError" });
  assert.throws(() => create("?", Symbol()), { name: "TypeError" });
  assert.throws(() => create("?", { is: Symbol() }), { name: "TypeError" });
  assert.throws(() => create("?", { get is() { throw new RangeError(); } }), { name: "RangeError" });
  assert.strictEqual(f.reserved(), 0);
  assert.deepStrictEqual(f.batches, []);
  assert.strictEqual(f.wrappers.size, 1);
});
