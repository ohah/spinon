import { expect, test } from "bun:test";
import { runInNewContext } from "node:vm";
import { readFacade } from "./read-facade";

// 읽기 전용 원본에 대해 façade가 보내는 변경 묶음을 기록한다. 실제 반영은 모바일 V8에서 확인한다.
function fixture(values: string[], depth = 1, attribute?: string, key = "title") {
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
        expect(wrappers.get(id)).toBe(value);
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
  expect(f.root.replaceChild(a, a)).toBe(a);
  expect(() => f.root.replaceChild(f.root, b)).toThrow();
  expect(f.batches).toHaveLength(0);
  f.reject();
  expect(() => f.root.replaceChild(b, a)).toThrow("묶음 거부");
  expect(f.batches).toEqual([[
    { type: "insertBefore", parent: 1, node: 3, before: 2 },
    { type: "remove", parent: 1, node: 2 },
  ]]);
});

test("분할의 범위 오류는 ID를 예약하지 않으며 변경 거절 시 새 객체 등록을 되돌린다", () => {
  const f = fixture(["앞뒤", "끝"]);
  const original = f.root.firstChild as Text;
  expect(() => original.splitText(3)).toThrow();
  expect(f.reserved()).toBe(0);
  f.reject();
  expect(() => original.splitText(1)).toThrow("묶음 거부");
  expect(f.reserved()).toBe(1);
  expect(f.wrappers.size).toBe(2);
  expect(f.wrappers.get(2)).toBe(original);
  expect(f.batches).toEqual([[
    { type: "setText", node: 2, data: "앞" },
    { type: "createText", id: 100000, data: "뒤" },
    { type: "insertBefore", node: 100000, parent: 1, before: 3 },
  ]]);
});

test("병합은 깊이 16384에서도 재귀 호출과 중간 객체 등록 없이 동작한다", () => {
  const depth = 16384;
  const f = fixture(["", "A", "", "B"], depth);
  f.root.normalize();
  expect(f.wrappers.size).toBe(1);
  expect(f.batches).toEqual([[
    { type: "remove", parent: depth, node: depth + 1 },
    { type: "remove", parent: depth, node: depth + 3 },
    { type: "remove", parent: depth, node: depth + 4 },
    { type: "setText", node: depth + 2, data: "AB" },
  ]]);
});

test("병합 256건은 한 번에 제출하고 257건이면 처음부터 제출하지 않는다", () => {
  const f = fixture(Array(256).fill("x"));
  f.root.normalize();
  expect(f.batches).toHaveLength(1);
  expect(f.batches[0]).toHaveLength(256);
  for (const data of [Array(257).fill("x"), Array(257).fill(""), ["x".repeat(1048576), "y"]]) {
    const tooMany = fixture(data);
    expect(() => tooMany.root.normalize()).toThrow(/한도/);
    expect(tooMany.batches).toHaveLength(0);
    expect(tooMany.reserved()).toBe(0);
  }
});

test("문자열 한도와 부분 변경은 치환 뒤 UTF-16 단위 수로 검사한다", () => {
  const data = "x".repeat(1048576);
  const f = fixture([data]);
  const text = f.root.firstChild as Text;
  expect(() => text.appendData("x")).toThrow(/한도/);
  expect(() => text.insertData(1, "🌐")).toThrow(/한도/);
  expect(() => text.replaceData(0, 1, "🌐")).toThrow(/한도/);
  expect(f.batches).toHaveLength(0);
  text.replaceData(1048574, 2, "🌐");
  expect(f.batches).toEqual([[{ type: "setText", node: 2, data: data.slice(2) + "🌐" }]]);
});

test("복제는 깊이 128과 256연산 경계까지 단일 묶음으로 연결한다", () => {
  const f = fixture(Array(127).fill("안"), 1, "");
  const copy = f.root.cloneNode(true);
  expect(f.batches).toHaveLength(1);
  expect(f.batches[0]).toHaveLength(256);
  expect(f.batches[0][1]).toEqual({ type: "setAttribute", node: 200000, name: "title", value: "" });
  expect(f.batches[0].at(-1)).toEqual({ type: "append", node: 200127, parent: 200000 });
  expect(f.wrappers.get(200000)).toBe(copy);
  expect(f.wrappers.size).toBe(2);
  const deep = fixture([], 128);
  deep.root.cloneNode(true);
  expect(deep.batches[0]).toHaveLength(255);
  expect(deep.batches[0].at(-1)).toEqual({ type: "append", node: 200127, parent: 200126 });
  const shallow = fixture([], 16384);
  shallow.root.cloneNode();
  expect(shallow.batches[0]).toHaveLength(1);
});

test("복제 한도 초과는 변경·번호 예약·wrapper 생성을 남기지 않는다", () => {
  for (const f of [fixture([], 16384), fixture(Array(128).fill("")), fixture([], 86, "x")]) {
    expect(() => f.root.cloneNode(true)).toThrow();
    expect(f.batches).toHaveLength(0);
    expect(f.reserved()).toBe(0);
    expect(f.wrappers.size).toBe(1);
  }
  const length = 1048576 - "http://www.w3.org/1999/xhtml".length - "div".length - "title".length;
  const data = "a".repeat(length);
  const exact = fixture([data], 1, "");
  exact.root.cloneNode(true);
  expect(exact.batches[0]).toHaveLength(4);
  const over = fixture([data], 1, "1");
  expect(() => over.root.cloneNode(true)).toThrow();
  expect(over.batches).toHaveLength(0);
  expect(over.wrappers.size).toBe(1);
});

test("전체 문서, 등록 충돌과 거부된 사본은 이전 등록을 유지한다", () => {
  const f = fixture(["🌐"]);
  expect(() => f.document.cloneNode(true)).toThrow("앱 문서");
  const prior = {};
  f.wrappers.set(200000, prior);
  expect(() => f.root.cloneNode(true)).toThrow();
  expect(f.wrappers.get(200000)).toBe(prior);
  expect(f.batches).toHaveLength(0);
  f.wrappers.delete(200000);
  f.reject();
  expect(() => f.root.cloneNode(true)).toThrow("묶음 거부");
  expect(f.batches).toHaveLength(1);
  expect(f.wrappers.size).toBe(1);
  expect(f.wrappers.get(1)).toBe(f.root);
  expect(f.reserved()).toBe(0);
});

test("문자열마다 연속 번호 하나를 쓰고 이동 대상과 겹치는 기준 형제를 건너뛴다", () => {
  const f = fixture(["A", "B", "C", "D"]);
  const [a, b, c] = Array.from(f.root.childNodes);
  a.after("첫", c, b, "", c);
  expect(f.batches).toEqual([[
    { type: "createText", id: 200000, data: "첫" },
    { type: "insertBefore", node: 200000, parent: 1, before: 5 },
    { type: "insertBefore", node: 3, parent: 1, before: 5 },
    { type: "createText", id: 200001, data: "" },
    { type: "insertBefore", node: 200001, parent: 1, before: 5 },
    { type: "insertBefore", node: 4, parent: 1, before: 5 },
  ]]);
  expect(f.reserved()).toBe(0);
  expect(f.wrappers.size).toBe(5);
});

test("재사용하는 자식은 교체 시 먼저 제거하지 않고 변환 오류와 순환은 제출하지 않는다", () => {
  const f = fixture(["A", "B"]);
  const a = f.root.firstChild!, b = f.root.lastChild!;
  expect(() => f.root.replaceChildren(a, f.root)).toThrow();
  expect(() => b.replaceWith(a, Symbol() as never)).toThrow();
  f.root.prepend();
  expect(f.batches).toHaveLength(0);
  f.reject();
  expect(() => f.root.replaceChildren(b, "!", b)).toThrow("묶음 거부");
  expect(f.batches).toEqual([[
    { type: "remove", parent: 1, node: 2 },
    { type: "createText", id: 200000, data: "!" },
    { type: "append", parent: 1, node: 200000 },
    { type: "append", parent: 1, node: 3 },
  ]]);
  expect(f.reserved()).toBe(0);
  expect(f.wrappers.size).toBe(3);
});

test("교체에서 제거 연산과 생성·연결의 합계를 제한하고 실패 후에도 번호를 예약하지 않는다", () => {
  const f = fixture(Array(254).fill("a"));
  expect(() => f.root.replaceChildren("a", "b")).toThrow();
  expect(() => f.root.prepend("a".repeat(1048576), "b")).toThrow();
  expect(() => f.root.append(...Array(129).fill(""))).toThrow();
  expect(f.batches).toHaveLength(0);
  f.root.replaceChildren("교체");
  f.root.append(...Array(128).fill(""));
  expect(f.batches.map(b => b.length)).toEqual([256, 256]);
  expect(f.reserved()).toBe(0);
  expect(f.wrappers.size).toBe(1);
});

test("단일 루트 문서의 삽입과 자기 교체, 빈 호출 처리 방식을 구별한다", () => {
  const f = fixture(["A"]);
  const root = f.root;
  expect(() => f.document.append(root)).toThrow();
  expect(() => f.document.prepend(f.root.firstChild!)).toThrow();
  expect(() => f.document.replaceChildren(root)).toThrow();
  expect(() => root.before(root)).toThrow();
  expect(() => root.after(root)).toThrow();
  expect(f.batches).toHaveLength(0);
  f.document.replaceChildren();
  expect(f.batches).toEqual([[{ type: "remove", parent: 0, node: 1 }]]);
});

test("속성 이름 목록과 force의 생략, 기존 값 보존 및 실패 시 재조회", () => {
  const absent = fixture([]);
  const el = absent.root;
  expect(el.hasAttributes()).toBe(false);
  expect(el.getAttributeNames()).toEqual([]);
  expect(el.toggleAttribute("TITLE", false)).toBe(false);
  expect(absent.batches).toEqual([]);
  expect(el.toggleAttribute("TITLE", undefined)).toBe(true);
  expect(absent.batches).toEqual([[{type:"setAttribute",node:1,name:"title",value:""}]]);
  const present = fixture([], 1, "보존");
  const item = present.root;
  expect(item.hasAttributes()).toBe(true);
  item.getAttributeNames().pop();
  expect(item.getAttributeNames()).toEqual(["title"]);
  expect(item.toggleAttribute("title", true)).toBe(true);
  expect(present.batches).toEqual([]);
  present.reject();
  expect(() => item.toggleAttribute("TITLE")).toThrow("묶음 거부");
  expect(present.batches).toEqual([[{type:"removeAttribute",node:1,name:"title"}]]);
  expect(item.getAttribute("title")).toBe("보존");
  expect(item.getAttributeNames()).toEqual(["title"]);
});

test("dataset은 같은 객체에서 호스트의 속성을 읽고 대입과 삭제만 전달한다", () => {
  const f = fixture([]);
  const element = f.root as HTMLElement;
  const map = element.dataset;
  expect(map).toBe(element.dataset);
  expect(Object.prototype.toString.call(map)).toBe("[object DOMStringMap]");
  expect(Object.keys(map)).toEqual([]);
  map.keyID = "문자";
  expect(f.batches).toEqual([[{type:"setAttribute",node:1,name:"data-key-i-d",value:"문자"}]]);
  expect(() => { map["x-y"] = "오류"; }).toThrow();
  expect(Reflect.defineProperty(map, "pin", {value:"거부", configurable:false})).toBe(false);
  expect(f.batches).toHaveLength(1);
  f.reject();
  expect(() => { map.value = "쓰기"; }).toThrow("묶음 거부");
  expect(map.value).toBeUndefined();
  const stored = fixture([],1,"저장","data-title");
  const tracked = (stored.root as HTMLElement).dataset;
  expect(Object.keys(tracked)).toEqual(["title"]);
  expect(tracked.title).toBe("저장");
  expect(delete tracked.title).toBe(true);
  expect(stored.batches).toEqual([[{type:"removeAttribute",node:1,name:"data-title"}]]);
});

test("요소 안팎의 편집은 문서 구조와 변경 한도를 먼저 확인한다", () => {
  const f = fixture(["기존"]);
  const root = f.root;
  expect(() => root.insertAdjacentText("beforebegin", "밖")).toThrow();
  expect(() => root.insertAdjacentElement("afterend", root)).toThrow();
  expect(() => root.insertAdjacentElement("beforeend", root)).toThrow();
  expect(() => root.insertAdjacentText("afterbegin", "a".repeat(1048577))).toThrow();
  expect(f.batches).toHaveLength(0);
  expect(f.reserved()).toBe(0);
  expect(root.insertAdjacentText("afterbegin", "")).toBeUndefined();
  expect(f.batches).toEqual([[
    { type: "createText", id: 200000, data: "" },
    { type: "insertBefore", parent: 1, node: 200000, before: 2 },
  ]]);
  expect(root.firstChild!.nodeValue).toBe("기존");
});

test("상대 위치 삽입 거부 시 텍스트와 이동 요청을 재시도하지 않는다", () => {
  const f = fixture(["기존"], 2);
  const root = f.root, child = root.firstElementChild!;
  f.reject();
  expect(() => root.insertAdjacentElement("beforeend", child)).toThrow("묶음 거부");
  expect(() => child.insertAdjacentText("afterend", "뒤")).toThrow("묶음 거부");
  expect(f.batches).toEqual([
    [{ type: "append", parent: 1, node: 2 }],
    [{ type: "createText", id: 200000, data: "뒤" }, { type: "append", parent: 1, node: 200000 }],
  ]);
  expect(child.parentNode).toBe(root);
  expect(f.reserved()).toBe(0);
});

test("깊은 태그와 클래스 검색은 결과를 꺼낼 때만 자손 래퍼를 등록한다", () => {
  const f = fixture(["글자"], 12000, "green blue green", "class");
  const tags = f.root.getElementsByTagName("diV");
  const selected = f.root.getElementsByClassName("blue green");
  expect(tags.length).toBe(11999);
  expect(selected.length).toBe(11999);
  expect(f.document.getElementsByTagName("*").length).toBe(12000);
  expect(f.root.getElementsByClassName("red").length).toBe(0);
  expect(tags.namedItem("없는 ID")).toBeNull();
  expect(f.document.getElementById("없는 ID")).toBeNull();
  expect(f.wrappers.size).toBe(1);
  expect(selected.item(11998)).toBe(tags[11998]);
  expect(f.wrappers.size).toBe(2);
  expect(f.batches).toHaveLength(0);
  expect(f.reserved()).toBe(0);
});

test("같은 기준의 태그·클래스·직계 목록은 서로 다른 검색과 소유자를 분리한다", () => {
  const f = fixture(["A"], 3, "div", "class");
  const source = f.root;
  const tags = source.getElementsByTagName("div");
  const classes = source.getElementsByClassName("div");
  expect(tags).not.toBe(classes);
  expect(tags).not.toBe(source.getElementsByTagName("DIV"));
  expect(tags).not.toBe(source.children);
  expect(source.children.length).toBe(1);
  expect(tags.length).toBe(2);
  expect(classes.length).toBe(2);
  expect(source.getElementsByClassName("div")).toBe(classes);
  expect(source.getElementsByTagName("div")).toBe(tags);
  expect(tags.item(0)!.getElementsByTagName("div")).not.toBe(tags);
  expect(tags.item(0)!.getElementsByTagName("div")[0]).toBe(classes.item(1));
  expect(f.batches).toHaveLength(0);
});

test("가져온 사본의 연산과 등록은 한도와 제출 실패를 지킨다", () => {
  const small = fixture(["서울"]);
  const copy = small.document.importNode(small.root!, true);
  expect(copy).not.toBe(small.root);
  expect(small.batches.map(ops => ops.length)).toEqual([3]);
  const over = fixture(Array(128).fill("가"));
  expect(() => over.document.importNode(over.root!, true)).toThrow();
  expect(over.batches).toHaveLength(0);
  expect(over.wrappers.has(200000)).toBe(false);
  const refused = fixture(["서울"]);
  refused.reject();
  expect(() => refused.document.importNode(refused.root!, true)).toThrow("묶음 거부");
  expect(refused.wrappers.has(200000)).toBe(false);
});

test("기존 자식 인수는 새 번호 없이 한 번 제거하며 제출 거부 때 원본 객체를 유지한다", () => {
  const f = fixture(["가"]);
  const child = f.root.firstChild!;
  f.reject();
  expect(() => f.document.adoptNode(child)).toThrow("묶음 거부");
  expect(f.batches).toEqual([[{ type: "remove", parent: 1, node: 2 }]]);
  expect(f.reserved()).toBe(0);
  expect(f.root.firstChild).toBe(child);
  expect(() => f.document.adoptNode(f.document)).toThrow();
  expect(f.batches).toHaveLength(1);
});

test("문서의 name 목록은 같은 이름의 태그와 분리하고 결과를 꺼낼 때만 래퍼를 만든다", () => {
  const f = fixture(["본문"], 12000, "div", "name");
  const list = f.document.getElementsByName("div");
  expect(list.length).toBe(12000);
  expect(f.document.getElementsByName("Div").length).toBe(0);
  expect(f.document.getElementsByName("div")).toBe(list);
  expect(list).not.toBe(f.document.getElementsByTagName("div"));
  expect(list).not.toBe(f.document.getElementsByClassName("div"));
  expect(list).not.toBe(f.document.childNodes);
  expect(list.item(12000)).toBeNull();
  expect(list[12000]).toBeUndefined();
  expect(f.wrappers.size).toBe(1);
  const last = list[11999];
  expect(last).toBe(list.item(11999));
  expect(f.wrappers.size).toBe(2);
  expect(list[0]).toBe(f.root);
  expect(f.batches).toHaveLength(0);
  expect(f.reserved()).toBe(0);
  expect(fixture([], 1, "", "name").document.getElementsByName("").length).toBe(1);
  expect(fixture([], 1, "", "other").document.getElementsByName("").length).toBe(0);
});
