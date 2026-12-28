import { expect, test } from "bun:test";
import { runInNewContext } from "node:vm";
import { readFacade } from "./read-facade";

// 읽기 전용 원본에 대해 façade가 보내는 변경 묶음을 기록한다. 실제 반영은 모바일 V8에서 확인한다.
function fixture(values: string[], depth = 1) {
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
      readDocument(kind: number, id: number, index: number) {
        const count = id < depth ? 1 : id === depth ? values.length : 0;
        const value = (n: number, exists = true) => ({ exists, value: n });
        switch (kind) {
          case 1: return id <= depth ? { value: 1, text: "DIV" } : { value: 3, text: "#text" };
          case 2: return value(Math.min(depth, id - 1));
          case 3: return value(count);
          case 4: return value(id + index + 1, index < count);
          case 5: return value(id + 1, id > depth && id < depth + values.length);
          case 6: return { text: values[id - depth - 1] };
          case 8: return value(100000 + reservations++);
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
  return { root, wrappers, batches, reserved: () => reservations, reject: () => { reject = true; } };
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
