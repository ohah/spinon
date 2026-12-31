import { test } from "node:test";
import { Assert } from "node:assert";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

import { readFacade } from "./read-facade.ts";

// 별도 VM에서 생성된 배열과 객체는 다른 프로토타입을 쓰지만 원소와 속성은 엄격히 비교한다.
const assert = new Assert({ strict: true, skipPrototype: true });

test("예제 번들이 HostDocument 커밋·rollback·getter 재진입·이벤트를 확인한다", () => {
  const source = readFileSync("app.js", "utf8");
  const facadeSource = readFacade();
  const batches: Array<unknown[]> = [];
  const texts: string[] = [];
  const createdNodes: Array<[number, string]> = [];
  const pendingNodeIds = new Set<number>();
  let eventHandler: ((nodeId: number) => void) | undefined;
  let active = false;
  let documentRevision = 0n;
  let renderTreeRevision = 0n;
  let nodes = new Map<number, "element" | "text">();
  let elementNames = new Map<number, string>();
  let textValues = new Map<number, string>();
  let connected = new Set<number>();
  let parents = new Map<number, number>();
  let children = new Map<number, number[]>([[0, []]]);
  let attributes = new Map<number, Map<string, string>>();
  // JS fixture는 V8 약한 handle GC가 아니라 live wrapper identity 연결만 흉내 낸다.
  const nodeWrappers = new Map<number, object>();
  const isWellFormedUtf16 = (value: string) => {
    for (let index = 0; index < value.length; index += 1) {
      const unit = value.charCodeAt(index);
      if (unit >= 0xd800 && unit <= 0xdbff) {
        const next = value.charCodeAt(index + 1);
        if (!(next >= 0xdc00 && next <= 0xdfff)) return false;
        index += 1;
      } else if (unit >= 0xdc00 && unit <= 0xdfff) {
        return false;
      }
    }
    return true;
  };

  const host = {
    createNode(id: number, tag: string) {
      createdNodes.push([id, tag]);
    },
    setText(text: string) {
      texts.push(text);
    },
    __internal: {
      getNodeWrapper(id: number) {
        return nodeWrappers.get(id);
      },
      registerNodeWrapper(id: number, wrapper: object) {
        const current = nodeWrappers.get(id);
        if (current !== undefined) return current === wrapper;
        nodeWrappers.set(id, wrapper);
        return true;
      },
      unregisterNodeWrapper(id: number, wrapper: object) {
        if (nodeWrappers.get(id) !== wrapper) return false;
        nodeWrappers.delete(id);
        return true;
      },
      commitDocumentBatch(operations: Array<Record<string, unknown>>) {
        if (!Array.isArray(operations)) throw new TypeError("배열 필요");
        if (active) throw new TypeError("중첩 호출");
        active = true;
        try {
          const operationCount = operations.length;
          if (operationCount > 256) throw new TypeError("작업 수 제한");
          const normalized: Array<Record<string, unknown>> = [];
          let batchStringUnits = 0;
          const readInteger = (value: unknown) => {
            if (
              typeof value !== "number" ||
              !Number.isInteger(value) ||
              value < -2_147_483_648 ||
              value > 2_147_483_647
            ) {
              throw new TypeError("정수 필드 형식 오류");
            }
            return value;
          };
          const readString = (value: unknown, maximum: number) => {
            if (typeof value !== "string" || value.length > maximum) {
              throw new TypeError("문자열 필드 형식 또는 길이 오류");
            }
            batchStringUnits += value.length;
            if (batchStringUnits > 1_048_576) throw new TypeError("묶음 문자열 상한");
            return value;
          };
          const readName = (value: unknown) => {
            const name = readString(value, 1024);
            if (!isWellFormedUtf16(name)) throw new TypeError("이름 UTF-16 오류");
            return name;
          };
          for (let index = 0; index < operationCount; index += 1) {
            const operation = operations[index];
            if (operation === undefined) throw new TypeError("빈 작업 슬롯");
            const type = operation.type;
            // Rust도 파싱된 생성 ID를 commit 성공 여부와 무관하게 소비한다.
            if (type === "createElement" || type === "createText") {
              pendingNodeIds.delete(operation.id as number);
            }
            if (typeof type !== "string" || type.length > 32) {
              throw new TypeError("작업 종류 문자열 형식 또는 길이 오류");
            }
            const parsed: Record<string, unknown> = { type };
            if (type === "createElement") {
              parsed.id = readInteger(operation.id);
              parsed.name = readName(operation.name);
              parsed.namespace = readName(
                operation.namespace ?? "http://www.w3.org/1999/xhtml",
              );
            } else if (type === "createText") {
              parsed.id = readInteger(operation.id);
              parsed.data = readString(operation.data, 1_048_576);
            } else if (type === "append" || type === "remove") {
              parsed.parent = readInteger(operation.parent);
              parsed.node = readInteger(operation.node);
            } else if (type === "insertBefore") {
              parsed.parent = readInteger(operation.parent);
              parsed.node = readInteger(operation.node);
              parsed.before = readInteger(operation.before);
            } else if (type === "setText") {
              parsed.node = readInteger(operation.node);
              parsed.data = readString(operation.data, 1_048_576);
            } else if (type === "setAttribute") {
              parsed.node = readInteger(operation.node);
              parsed.name = readName(operation.name);
              parsed.value = readString(operation.value, 1_048_576);
            } else if (type === "removeAttribute") {
              parsed.node = readInteger(operation.node);
              parsed.name = readName(operation.name);
            } else {
              throw new TypeError("지원하지 않는 변경 종류");
            }
            normalized.push(parsed);
          }
          batches.push(normalized);

          const nextNodes = new Map(nodes);
          const nextElementNames = new Map(elementNames);
          const nextTextValues = new Map(textValues);
          const nextConnected = new Set(connected);
          const nextParents = new Map(parents);
          const nextChildren = new Map(
            [...children].map(([id, childIds]) => [id, [...childIds]]),
          );
          const nextAttributes = new Map(
            [...attributes].map(([id, values]) => [id, new Map(values)]),
          );
          let changed = false;
          for (const operation of normalized) {
            const type = operation.type;
            const id = operation.id as number | undefined;
            const node = operation.node as number | undefined;
            if (type === "createElement" || type === "createText") {
              if (id === undefined || id <= 0 || nextNodes.has(id)) {
                throw new TypeError("중복 노드");
              }
              nextNodes.set(id, type === "createElement" ? "element" : "text");
              nextChildren.set(id, []);
              if (type === "createElement") nextElementNames.set(id, operation.name as string);
              if (type === "createText") nextTextValues.set(id, operation.data as string);
              if (type === "createElement") nextAttributes.set(id, new Map());
              changed = true;
            } else if (type === "append") {
              const parent = operation.parent as number;
              const childId = node as number;
              if (!nextNodes.has(childId) || (parent !== 0 && !nextNodes.has(parent))) {
                throw new TypeError("없는 노드");
              }
              if (nextParents.has(childId)) {
                const oldParent = nextParents.get(childId)!;
                nextChildren.set(oldParent, nextChildren.get(oldParent)!.filter((id) => id !== childId));
              }
              nextParents.set(childId, parent);
              nextChildren.get(parent)!.push(childId);
              nextConnected.add(node as number);
              if (parent !== 0) nextConnected.add(parent);
              changed = true;
            } else if (type === "insertBefore") {
              const parent = operation.parent as number;
              const childId = node as number;
              const before = operation.before as number;
              if (!nextNodes.has(childId)) throw new TypeError("없는 노드");
              if (parent !== 0 && !nextNodes.has(parent)) {
                throw new TypeError("없는 부모");
              }
              const siblings = nextChildren.get(parent)!;
              if (!siblings.includes(before)) throw new TypeError("없는 기준 노드");
              if (childId === before) continue;
              if (nextParents.has(childId)) {
                const oldParent = nextParents.get(childId)!;
                nextChildren.set(oldParent, nextChildren.get(oldParent)!.filter((id) => id !== childId));
              }
              const insertionPoint = nextChildren.get(parent)!.indexOf(before);
              nextChildren.get(parent)!.splice(insertionPoint, 0, childId);
              nextParents.set(childId, parent);
              nextConnected.add(node as number);
              if (parent !== 0) nextConnected.add(parent);
              changed = true;
            } else if (type === "remove") {
              const parent = operation.parent as number;
              const childId = node as number;
              if (!nextNodes.has(childId) || nextParents.get(childId) !== parent) {
                throw new TypeError("없는 자식 노드");
              }
              nextChildren.set(parent, nextChildren.get(parent)!.filter((id) => id !== childId));
              nextParents.delete(childId);
              nextConnected.delete(node as number);
              changed = true;
            } else if (type === "setText") {
              if (nextNodes.get(node as number) !== "text") throw new TypeError("텍스트 노드 아님");
              const value = operation.data as string;
              if (nextTextValues.get(node as number) !== value) {
                nextTextValues.set(node as number, value);
                changed = true;
              }
            } else if (type === "setAttribute") {
              if (nextNodes.get(node as number) !== "element") throw new TypeError("요소가 아님");
              const name = operation.name as string;
              const value = operation.value as string;
              if (nextAttributes.get(node as number)!.get(name) !== value) {
                nextAttributes.get(node as number)!.set(name, value);
                changed = true;
              }
            } else if (type === "removeAttribute") {
              if (nextNodes.get(node as number) !== "element") throw new TypeError("요소가 아님");
              changed = nextAttributes.get(node as number)!.delete(operation.name as string) || changed;
            } else {
              throw new TypeError("지원하지 않는 작업");
            }
          }

          if (changed) {
            nodes = nextNodes;
            elementNames = nextElementNames;
            textValues = nextTextValues;
            connected = nextConnected;
            parents = nextParents;
            children = nextChildren;
            attributes = nextAttributes;
            documentRevision += 1n;
            if (normalized.some((operation) => operation.type === "append") ||
                normalized.some((operation) => operation.type === "setText" && connected.has(operation.node as number))) {
              renderTreeRevision += 1n;
            }
          }
          return {
            changed,
            documentRevision,
            renderTreeRevision,
            nodeCount: BigInt(nodes.size),
          };
        } finally {
          active = false;
        }
      },
      readDocument(kind: number, nodeId: number, index = 0, name = "") {
        if (kind === 8) {
          if (pendingNodeIds.size >= 256) {
            throw new Error("QuotaExceededError: 대기 중인 노드 ID 한도");
          }
          const nextId = Math.max(0, ...nodes.keys(), ...pendingNodeIds) + 1;
          pendingNodeIds.add(nextId);
          return { exists: true, value: nextId, text: "" };
        }
        if (kind === 15 && nodes.get(nodeId) === "element") {
          return { exists: true, text: index === 0 ? "http://www.w3.org/1999/xhtml" : elementNames.get(nodeId)! };
        }
        if (kind === 1) {
          const type = nodes.get(nodeId);
          if (type === undefined) throw new TypeError("없는 노드");
          const localName = type === "element" ? elementNames.get(nodeId)! : "#text";
          return {
            exists: true,
            value: type === "element" ? 1 : 3,
            text: type === "element" ? localName.toUpperCase() : localName,
          };
        }
        if (kind === 2) {
          return parents.has(nodeId)
            ? { exists: true, value: parents.get(nodeId)!, text: "" }
            : { exists: false, value: 0, text: "" };
        }
        if (kind === 3) {
          return { exists: true, value: children.get(nodeId)?.length ?? 0, text: "" };
        }
        if (kind === 4) {
          const childId = children.get(nodeId)?.[index];
          return childId === undefined
            ? { exists: false, value: 0, text: "" }
            : { exists: true, value: childId, text: "" };
        }
        if (kind === 5) {
          const parent = parents.get(nodeId);
          const siblings = parent === undefined ? [] : children.get(parent) ?? [];
          const nextId = siblings[siblings.indexOf(nodeId) + 1];
          return nextId === undefined
            ? { exists: false, value: 0, text: "" }
            : { exists: true, value: nextId, text: "" };
        }
        if (kind === 6) {
          const collect = (id: number): string =>
            nodes.get(id) === "text"
              ? textValues.get(id) ?? ""
              : (children.get(id) ?? []).map(collect).join("");
          return { exists: true, value: 0, text: collect(nodeId) };
        }
        if (kind === 7) {
          const value = attributes.get(nodeId)?.get(name);
          return value === undefined
            ? { exists: false, value: 0, text: "" }
            : { exists: true, value: 0, text: value };
        }
        throw new TypeError("알 수 없는 조회 종류");
      },
    },
    onEvent(handler: (nodeId: number) => void) {
      eventHandler = handler;
    },
  };

  const context = { spinon: host, TypeError };
  runInNewContext(`${facadeSource}\n${source}`, context);
  assert.strictEqual(Object.hasOwn(host.__internal, "getNodeWrapper"), false);
  assert.strictEqual(Object.hasOwn(host.__internal, "registerNodeWrapper"), false);
  assert.strictEqual(Object.hasOwn(host.__internal, "unregisterNodeWrapper"), false);
  assert.deepStrictEqual(batches.slice(0, 5), [
    [
      {
        type: "createElement",
        id: 1,
        name: "div",
        namespace: "http://www.w3.org/1999/xhtml",
      },
      { type: "createText", id: 2, data: "ready" },
      { type: "append", parent: 0, node: 1 },
      { type: "append", parent: 1, node: 2 },
      { type: "setAttribute", node: 1, name: "class", value: "counter" },
    ],
    [{ type: "setText", node: 999, data: "must roll back" }],
    [
      { type: "createText", id: 3, data: "temporary" },
      { type: "append", parent: 1, node: 3 },
      { type: "insertBefore", parent: 1, node: 3, before: 2 },
      { type: "setText", node: 2, data: "\uD800" },
      { type: "setText", node: 2, data: "ready" },
      { type: "setAttribute", node: 1, name: "data-temp", value: "yes" },
      { type: "removeAttribute", node: 1, name: "data-temp" },
      { type: "remove", parent: 1, node: 3 },
    ],
    [],
    [{ type: "setText", node: 2, data: "ready" }],
  ]);
  assert.strictEqual(batches.slice(5, -1).every((batch) => batch.length <= 1), true);
  assert.deepStrictEqual(createdNodes, [[1, "view"]]);
  assert.deepStrictEqual(texts, ["문서 revision 1 · 노드 2"]);
  assert.notStrictEqual(eventHandler, undefined);

  eventHandler?.(7);
  assert.deepStrictEqual(batches.at(-1), [
    { type: "setText", node: 2, data: "이벤트:7" },
  ]);
  assert.deepStrictEqual(createdNodes, [
    [1, "view"],
    [8, "text"],
  ]);
  assert.strictEqual(texts.at(-1), `이벤트:7 · 문서 revision ${documentRevision}`);
});

test("DOM façade가 노드 ID 한도 오류를 QuotaExceededError로 전달한다", () => {
  const facadeSource = readFacade();
  const host = {
    __internal: {
      getNodeWrapper() {
        return undefined;
      },
      registerNodeWrapper() {
        return true;
      },
      unregisterNodeWrapper() {
        return true;
      },
      readDocument() {
        throw new Error("QuotaExceededError: 노드 연결 키 공간을 모두 사용했습니다");
      },
      commitDocumentBatch() {
        throw new Error("생성 단계까지 도달하면 안 됩니다");
      },
    },
  };
  const context: { spinon: typeof host; TypeError: TypeError; document?: Document; DOMException?: typeof DOMException } = {
    spinon: host,
    TypeError,
  };
  runInNewContext(facadeSource, context);

  let caught: unknown;
  try {
    context.document?.createElement("div");
  } catch (error) {
    caught = error;
  }

  assert.ok(caught instanceof context.DOMException);
  assert.strictEqual((caught as Error & { name: string }).name, "QuotaExceededError");
});

test("ID 검색은 반환할 요소만 등록하고 잘못된 인덱스는 호스트로 넘기지 않는다", () => {
  const wrappers = new Map<number, object>();
  const children: number[][] = [[1], [2, 4], [3], [], []];
  const host = {
    __internal: {
      getNodeWrapper: (id: number) => wrappers.get(id),
      registerNodeWrapper(id: number, node: object) {
        wrappers.set(id, node);
        return true;
      },
      unregisterNodeWrapper: (id: number) => wrappers.delete(id),
      readDocument(kind: number, id: number, index: number, name: string) {
        if (kind === 1) return { value: 1, text: "DIV" };
        if (kind === 15 && index === 0) return { text: "http://www.w3.org/1999/xhtml" };
        if (kind === 15 && index === 1) return { text: "div" };
        if (kind === 3) return { value: children[id].length };
        if (kind === 4) {
          if (index < 0 || index > 0x7fffffff) throw Error("범위 밖 조회");
          const value = children[id][index];
          return { exists: value !== undefined, value };
        }
        if (kind === 7 && name === "id") {
          const exists = id === 3 || id === 4;
          return { exists, text: exists ? "같음" : "" };
        }
        throw Error("예상하지 않은 호스트 호출");
      },
    },
  };
  const context = { spinon: host } as { spinon: typeof host; document: Document };
  runInNewContext(readFacade(), context);
  const doc = context.document;
  assert.strictEqual(doc.getElementById("없음"), null);
  assert.strictEqual(doc.childNodes.item(-1), null);
  assert.strictEqual(doc.childNodes[2147483648], undefined);
  assert.strictEqual(wrappers.size, 0);
  const found = doc.getElementById("같음");
  assert.deepStrictEqual([...wrappers.keys()], [3]);
  assert.strictEqual(found, wrappers.get(3));
  assert.strictEqual(doc.getElementById("같음"), found);
  children[1].reverse();
  assert.strictEqual(doc.getElementById("같음"), wrappers.get(4));
  assert.deepStrictEqual([...wrappers.keys()], [3, 4]);
});

test("깊은 경로의 순서와 루트 조회는 중간 wrapper나 새 ID를 요구하지 않는다", () => {
  const depth = 16384;
  const wrappers = new Map<number, object>();
  const host = {
    __internal: {
      getNodeWrapper: (id: number) => wrappers.get(id),
      registerNodeWrapper(id: number, node: object) {
        wrappers.set(id, node);
        return true;
      },
      unregisterNodeWrapper: (id: number) => wrappers.delete(id),
      readDocument(kind: number, id: number, index: number, name: string) {
        if (kind === 1) return { value: 1, text: "DIV" };
        if (kind === 15 && index === 0) return { text: "http://www.w3.org/1999/xhtml" };
        if (kind === 15 && index === 1) return { text: "div" };
        if (kind === 2 && id > 0) return { exists: true, value: id - 1 };
        if (kind === 3) return { value: id < depth ? 1 : 0 };
        if (kind === 4 && index === 0 && id < depth) return { exists: true, value: id + 1 };
        if (kind === 7 && name === "id") return { exists: id === depth, text: id === depth ? "끝" : "" };
        throw Error("예상하지 않은 호스트 호출");
      },
    },
  };
  const context = { spinon: host } as { spinon: typeof host; document: Document };
  runInNewContext(readFacade(), context);
  const doc = context.document;
  const end = doc.getElementById("끝")!;
  assert.strictEqual(end.getRootNode(), doc);
  assert.strictEqual(end.compareDocumentPosition(doc), 10);
  assert.strictEqual(doc.compareDocumentPosition(end), 20);
  assert.deepStrictEqual([...wrappers.keys()], [depth]);
});

test("classList가 검증·커밋 실패 후 부분 변경을 남기지 않고 호스트 값을 다시 읽는다", () => {
  let value = " 먼저  뒤 ";
  let attempts = 0;
  const host = {
    __internal: {
      getNodeWrapper() { return undefined; },
      registerNodeWrapper() { return true; },
      unregisterNodeWrapper() { return true; },
      readDocument(kind: number, id: number, index: number, name: string) {
        if (kind === 4 && id === 0 && index === 0) return { exists: true, value: 1 };
        if (kind === 1 && id === 1) return { value: 1, text: "DIV" };
        if (kind === 15 && index === 0 && id === 1) return { text: "http://www.w3.org/1999/xhtml" };
        if (kind === 15 && index === 1 && id === 1) return { text: "div" };
        if (kind === 7 && id === 1 && name === "class") return { exists: true, text: value };
        throw Error("예상하지 않은 조회");
      },
      commitDocumentBatch(operations: Array<{ value: string }>) {
        attempts++;
        assert.strictEqual(operations.length, 1);
        if (attempts === 1) throw Object.assign(Error("호스트 한도"), { name: "QuotaExceededError" });
        value = operations[0].value;
      },
    },
  };
  const context = { spinon: host } as { spinon: typeof host; document: Document };
  runInNewContext(readFacade(), context);
  const element = context.document.documentElement;
  const tokens = element.classList;
  assert.throws(() => tokens.remove("먼저", "공 백"));
  assert.strictEqual(attempts, 0);
  assert.throws(() => tokens.add("다음", "마지막"), /호스트 한도/);
  assert.strictEqual(attempts, 1);
  assert.strictEqual(tokens.value, " 먼저  뒤 ");
  assert.deepStrictEqual([...tokens], ["먼저", "뒤"]);
  value = "외부  변경";
  assert.strictEqual(tokens, element.classList);
  assert.strictEqual(tokens.toggle("새것", true), true);
  assert.strictEqual(attempts, 2);
  assert.strictEqual(value, "외부 변경 새것");
});

test("textContent는 ID를 예약하기 전에 한도를 검사하고 자식 교체 전체를 한 번에 요청한다", () => {
  let reserved = 0;
  let count = 2;
  const commits: unknown[][] = [];
  const host = {
    __internal: {
      getNodeWrapper() { return undefined; },
      registerNodeWrapper() { return true; },
      unregisterNodeWrapper() { return true; },
      readDocument(kind: number, id: number, index: number) {
        if (kind === 4 && id === 0 && index === 0) return { exists: true, value: 1 };
        if (kind === 1 && id === 1) return { value: 1, text: "DIV" };
        if (kind === 15 && index === 0 && id === 1) return { text: "http://www.w3.org/1999/xhtml" };
        if (kind === 15 && index === 1 && id === 1) return { text: "div" };
        if (kind === 3 && id === 1) return { value: count };
        if (kind === 4 && id === 1 && index < count) return { exists: true, value: 2 + index };
        if (kind === 8) return { value: 300 + reserved++ };
        throw Error("예상하지 않은 조회");
      },
      commitDocumentBatch(operations: unknown[]) {
        commits.push(operations);
        if (commits.length === 1) throw Error("묶음 거부");
      },
    },
  };
  const context = { spinon: host } as { spinon: typeof host; document: Document };
  runInNewContext(readFacade(), context);
  const doc = context.document;
  const box = doc.documentElement;
  const huge = "가".repeat(1_048_577);
  assert.throws(() => doc.createElement("a".repeat(1025)));
  assert.throws(() => doc.createTextNode(huge));
  assert.throws(() => { box.textContent = huge; });
  count = 255;
  assert.throws(() => { box.textContent = "교체"; });
  assert.strictEqual(reserved, 0);
  assert.strictEqual(commits.length, 0);
  count = 2;
  assert.throws(() => { box.textContent = "처음"; }, /묶음 거부/);
  box.textContent = "다음";
  const removed = [
    { type: "remove", parent: 1, node: 2 },
    { type: "remove", parent: 1, node: 3 },
  ];
  assert.deepStrictEqual(commits, [
    [...removed, { type: "createText", id: 300, data: "처음" }, { type: "append", parent: 1, node: 300 }],
    [...removed, { type: "createText", id: 301, data: "다음" }, { type: "append", parent: 1, node: 301 }],
  ]);
  count = 256;
  box.textContent = "";
  assert.strictEqual(commits[2].length, 256);
  assert.strictEqual(reserved, 2);
});

test("제출 전, 분리, 미지원 배치와 유효한 0 크기를 구별한다", () => {
  let stage = "pending";
  const host = {
    __internal: {
      getNodeWrapper() { return undefined; },
      registerNodeWrapper() { return true; },
      unregisterNodeWrapper() { return true; },
      readDocument(kind: number, id: number, index: number) {
        if (kind === 4 && id === 0 && index === 0) return { exists: true, value: 1 };
        if (kind === 1 && id === 1) return { value: 1, text: "DIV" };
        if (kind === 15 && index === 0 && id === 1) return { text: "http://www.w3.org/1999/xhtml" };
        if (kind === 15 && index === 1 && id === 1) return { text: "div" };
        if (kind !== 10 || id !== 1) throw Error("예상하지 않은 조회");
        if (stage === "pending") return { exists: false, value: 1 };
        if (stage === "detached") return { exists: false, value: 0 };
        if (stage === "fragment") return { exists: true, text: "null" };
        if (stage === "keywords") return { exists: true, text: JSON.stringify({
          "z-index":"-3", "pointer-events":"none", "font-weight":"700", "isolation":"isolate",
          "border-top-style":"solid", "border-right-style":"none", "border-bottom-style":"solid", "border-left-style":"none",
        }) };
        if (stage === "transform") return { exists: true, text: '{"width":12}' };
        return { exists: true, text: '{"rect":[15,12,0,0],"width":0}' };
      },
    },
  };
  const context = { spinon: host } as { spinon: typeof host; document: Document; getComputedStyle: typeof getComputedStyle };
  runInNewContext(readFacade(), context);
  const box = context.document.documentElement;
  const style = context.getComputedStyle(box);
  const rect = () => box.getBoundingClientRect();
  const problem = (call: () => unknown) => {
    try { call(); } catch (e) { return (e as Error).name; }
    return "오류 없음";
  };
  assert.strictEqual(problem(rect), "InvalidStateError");
  assert.strictEqual(problem(() => style.width), "InvalidStateError");
  stage = "detached";
  assert.strictEqual(rect().x, 0);
  assert.strictEqual(style.width, "");
  assert.strictEqual(style.zIndex, "");
  stage = "keywords";
  assert.strictEqual(style.zIndex, "-3");
  assert.strictEqual(style.fontWeight, "700");
  assert.strictEqual(style.pointerEvents, "none");
  assert.strictEqual(style.getPropertyValue("POINTER-EVENTS"), "none");
  assert.strictEqual(style.borderStyle, "solid none");
  assert.deepStrictEqual(Array.from(style), ["border-bottom-style","border-left-style","border-right-style",
    "border-top-style","font-weight","isolation","pointer-events","z-index"]);
  assert.strictEqual(problem(() => { style.zIndex = "1"; }), "NoModificationAllowedError");
  stage = "fragment";
  assert.strictEqual(problem(rect), "NotSupportedError");
  stage = "transform";
  assert.strictEqual(problem(rect), "NotSupportedError");
  assert.strictEqual(style.width, "12px");
  stage = "empty";
  assert.strictEqual(rect().x, 15);
  assert.strictEqual(style.width, "0px");
  assert.strictEqual(problem(() => context.getComputedStyle(box, "::after")), "NotSupportedError");
});

// 장면 교체 시점과 타이머 실행 순서를 제어하는 내부 JS 검사다.
function observerSession(rejectFirst = false) {
  const wrappers = new Map<number, object>();
  const timers: Array<() => void> = [];
  const errors: Array<() => void> = [];
  const signals: boolean[][] = [];
  const values = [1, 2].map(() => ({
    stamp: "1", viewport: [100, 100], content: [4, 4, 20, 10], rect: [0, 0, 30, 20],
  }));
  const host = {
    __internal: {
      getNodeWrapper(id: number) { return wrappers.get(id); },
      registerNodeWrapper(id: number, value: object) { wrappers.set(id, value); return true; },
      unregisterNodeWrapper() { return true; },
      readDocument(kind: number, id: number, index: number) {
        if (kind === 4 && id < 2 && index === 0) return { exists: true, value: id+1 };
        if (kind === 1 && (id === 1 || id === 2)) return { value: 1, text: "DIV" };
        if (kind === 15 && index === 0 && (id === 1 || id === 2)) return { text: "http://www.w3.org/1999/xhtml" };
        if (kind === 15 && index === 1 && (id === 1 || id === 2)) return { text: "div" };
        if (kind === 2 && (id === 1 || id === 2)) return { exists:true, value:id-1 };
        if (kind === 10) {
          const value = values[id-1];
          if (value.stamp === "대기") return { exists: false, value: 1 };
          if (value.stamp === "분리") return { exists: false, value: 0 };
          return { exists: true, text: JSON.stringify(value) };
        }
        throw Error("예상하지 않은 조회");
      },
    },
  };
  const context = { spinon: host, queueMicrotask: (fn: () => void) => errors.push(fn) } as unknown as Window & typeof globalThis;
  const install = runInNewContext(readFacade(), context);
  assert.strictEqual(context.ResizeObserver, undefined);
  const frame = install.observers((...flags: boolean[]) => signals.push(flags), (fn: () => void) => {
    if (rejectFirst) {
      rejectFirst = false;
      throw new RangeError("타이머 가득 참");
    }
    timers.push(fn);
  });
  const first = context.document.documentElement;
  const second = first.firstChild as Element;
  return { context, frame, signals, timers, errors, values, first, second };
}

test("한 장면을 모두 읽을 때까지 대기하며 늦은 제출을 계속 재요청하지 않는다", () => {
  const {context, frame, signals, values, first, second, errors} = observerSession();
  const sizes: number[][] = [];
  const a = new context.ResizeObserver(() => { throw Error("첫 콜백"); });
  const b = new context.ResizeObserver(rows => sizes.push(rows.map(row => row.contentRect.width)));
  b.observe(first);
  b.observe(second);
  a.observe(first, {box:"border-box"});
  assert.throws(() => b.observe(first, {box:"pixel" as ResizeObserverBoxOptions}));
  assert.throws(() => b.observe({} as Element));
  signals.length = 0;
  values[1].stamp = "2";
  for(let i=0;i<6;i++) frame(i);
  assert.deepStrictEqual(signals, [[true,true],[true,true]]);
  assert.deepStrictEqual(sizes, []);
  values[0].stamp = "2";
  frame(10);
  assert.deepStrictEqual(sizes, [[20,20]]);
  assert.throws(errors.shift(), /첫 콜백/);
  values[0].content[2] = 12;
  values[1].stamp = "대기";
  frame(11);
  assert.strictEqual(sizes.length, 1);
  values[1].stamp = "분리";
  frame(12);
  frame(13);
  assert.deepStrictEqual(sizes, [[20,20],[12,0]]);
  assert.strictEqual(errors.length, 0);
  a.disconnect();
  b.disconnect();
  assert.deepStrictEqual(signals.at(-1), [false,false]);
});

test("경계를 맞댄 상자, 임계값, 대기열 소비와 콜백 중 해제를 구분한다", () => {
  const {context, frame, timers, values, first, signals} = observerSession();
  const seen: number[] = [];
  const create = (options: IntersectionObserverInit) => new context.IntersectionObserver(() => {}, options);
  assert.throws(() => create({threshold:-1}));
  assert.throws(() => create({threshold:Number.NaN}));
  assert.strictEqual(create({root:first}).root, first);
  assert.strictEqual(create({root:context.document}).root, context.document);
  assert.throws(() => create({root:{} as Element}));
  assert.throws(() => create({rootMargin:"1em"}));
  assert.strictEqual(create({rootMargin:"1px"}).rootMargin, "1px 1px 1px 1px");
  const watch = new context.IntersectionObserver((entries, self) => {
    seen.push(...entries.map(entry => entry.intersectionRatio));
    self.disconnect();
  }, {threshold:[1,0.5,0]});
  assert.deepStrictEqual(watch.thresholds, [0,0.5,1]);
  watch.observe(first);
  watch.observe(first);
  values[0].rect[0] = -30;
  frame(8);
  const [entry] = watch.takeRecords();
  assert.strictEqual(entry.isIntersecting, true);
  assert.strictEqual(entry.intersectionRatio, 0);
  assert.strictEqual(entry.time, 8);
  assert.deepStrictEqual(watch.takeRecords(), []);
  timers.shift()!();
  values[0].rect[0] = -25;
  frame(9);
  assert.strictEqual(timers.length, 0);
  values[0].rect[0] = -15;
  frame(10);
  frame(11);
  assert.strictEqual(timers.length, 1);
  assert.deepStrictEqual(seen, []);
  timers.shift()!();
  assert.deepStrictEqual(seen, [0.5]);
  values[0].rect[0] = 0;
  frame(12);
  assert.strictEqual(timers.length, 0);
  assert.deepStrictEqual(signals.at(-1), [false,false]);
});

test("교차 전달 예약 실패 시 같은 장면을 다시 읽고 한 작업으로 모아 보낸다", () => {
  const {context, frame, timers, first, signals} = observerSession(true);
  const trace: string[] = [];
  const a = new context.IntersectionObserver(() => trace.push("교차1"));
  const b = new context.IntersectionObserver(() => trace.push("교차2"));
  const resize = new context.ResizeObserver(() => trace.push("크기"));
  b.observe(first);
  resize.observe(first);
  a.observe(first);
  assert.throws(() => frame(1), /타이머 가득 참/);
  assert.deepStrictEqual(signals.at(-1), [true,true]);
  assert.deepStrictEqual(a.takeRecords(), []);
  assert.deepStrictEqual(trace, []);
  frame(2);
  frame(3);
  assert.strictEqual(timers.length, 1);
  assert.deepStrictEqual(trace, ["크기"]);
  timers.shift()!();
  assert.deepStrictEqual(trace, ["크기","교차1","교차2"]);
});

test("임계값과 등록 한도를 넘을 때 기존 관찰과 해제한 자리를 보존한다", () => {
  const {context, first, second, frame} = observerSession();
  let calls = 0;
  const thresholds = Array(257).fill(0.5);
  assert.throws(() => new context.IntersectionObserver(() => {}, {threshold:thresholds}));
  const watches = Array.from({length:512}, () => new context.ResizeObserver(() => calls++));
  for(const observer of watches) observer.observe(first);
  assert.throws(() => watches[0].observe(second));
  watches[0].observe(first);
  watches[1].unobserve(first);
  watches[1].observe(second);
  frame(1);
  assert.strictEqual(calls, 512);
  for(const observer of watches) observer.disconnect();
});

test("교차 여백의 CSS 입력을 네 변으로 펼치고 경계 밖 값과 잘못된 문법을 구분한다", () => {
  const {context} = observerSession();
  const create = (rootMargin: string) => new context.IntersectionObserver(() => {}, {rootMargin});
  for (const [input, expected] of [
    ["", "0px 0px 0px 0px"],
    ["-0% 1.9PX", "0% 1px 0% 1px"],
    ["1e2px/**/-1.5px +.5%", "100px -2px 0.5% -2px"],
    ["1px 2% 3px 4%", "1px 2% 3px 4%"],
    ["20.1234567%", "20.1235% 20.1235% 20.1235% 20.1235%"],
  ]) assert.strictEqual(create(input).rootMargin, expected);
  for (const input of ["0", "1px2px", "1px-2px", "2em", "3px,", "calc(1px + 2px)", "1px ".repeat(5)]) {
    assert.throws(() => create(input), { name:"SyntaxError", code:12 });
  }
  assert.throws(() => create("1e30px"), {name:"NotSupportedError"});
  assert.throws(() => create(Symbol() as unknown as string));
});

test("뷰포트 밖의 조상 창은 여백과 별개이며 축마다 백분율의 기준을 다시 잡는다", () => {
  const {context, frame, values, first} = observerSession();
  const watch = (rootMargin: string) => {
    const observer = new context.IntersectionObserver(() => {}, {rootMargin, threshold:[0,0.5,1]});
    observer.observe(first);
    return observer;
  };
  const plain = watch("0px"), expand = watch("10% 0px 0px 20%"), shrink = watch("-100%");
  Object.assign(values[0], {viewport:[320,160],scale:2.625,rect:[-40,0,80,64],clip:[-24,null,96,null]});
  frame(1);
  assert.strictEqual(plain.takeRecords()[0].intersectionRatio, 0.5);
  const [entry] = expand.takeRecords();
  assert.strictEqual(entry.intersectionRatio, Math.fround(0.8));
  assert.strictEqual(entry.intersectionRect.x, -24);
  assert.strictEqual(entry.rootBounds!.x, -64);
  assert.strictEqual(entry.rootBounds!.y, -16);
  const [empty] = shrink.takeRecords();
  assert.strictEqual(empty.rootBounds!.width, 0);
  assert.strictEqual(empty.rootBounds!.height, 0);
  assert.strictEqual(empty.isIntersecting, false);
  Object.assign(values[0], {stamp:"2",viewport:[32,16]});
  frame(2);
  // 세로로 16px만 남으면서 0.5 아래로 내려가 한 번 알린다.
  const changed = expand.takeRecords();
  assert.strictEqual(changed.length, 1);
  assert.ok(Math.abs(changed[0].intersectionRatio - ((32 + 16/2.625)*16/(80*64))) < 5e-8);
  frame(2.5);
  assert.deepStrictEqual(expand.takeRecords(), []);
  expand.unobserve(first);
  expand.observe(first);
  frame(3);
  const [small] = expand.takeRecords();
  assert.ok(Math.abs(small.rootBounds!.x - (-16/2.625)) < 5e-8);
  assert.ok(Math.abs(small.rootBounds!.y - (-4/2.625)) < 5e-8);
});

test("계산 스타일의 번호와 순회는 현재 장면에서 사용할 수 있는 개별 속성만 보여 준다", () => {
  const {context, first, values} = observerSession();
  const style = context.getComputedStyle(first);
  const box = values[0];
  Object.assign(box, {display:"block",height:20,width:30,position:"static",margin:[0,1,2,3],
    "overflow-x":"hidden","overflow-y":"hidden",opacity:null});
  const expected = ["display","height","margin-bottom","margin-left","margin-right","margin-top",
    "overflow-x","overflow-y","position","width"];
  assert.strictEqual(style.length, expected.length);
  assert.deepStrictEqual(Array.from(style), expected);
  assert.deepStrictEqual(Object.keys(style), expected.map((_,i) => String(i)));
  assert.strictEqual(style.margin, "0px 1px 2px 3px");
  assert.strictEqual(style.overflow, "hidden");
  assert.strictEqual(style[2], "margin-bottom");
  assert.deepStrictEqual(Object.getOwnPropertyDescriptor(style, "2"), {
    value:"margin-bottom",writable:false,configurable:true,enumerable:true,
  });
  assert.strictEqual(Reflect.set(style,"2","a"), true);
  assert.strictEqual(Reflect.defineProperty(style,"2",{value:"a"}), true);
  assert.strictEqual(Reflect.deleteProperty(style,"2"), false);
  assert.strictEqual(style[2], "margin-bottom");
  assert.strictEqual(Reflect.has(style,"01"), false);
  assert.strictEqual(Reflect.has(style,String(style.length)), false);
  assert.strictEqual(style.item(-1), "");
  assert.strictEqual(style.item(2**32), "display");
  const iterator = style[Symbol.iterator]();
  assert.strictEqual(iterator.next().value, "display");
  box.stamp = "대기";
  assert.throws(() => style.length, {name:"InvalidStateError"});
  assert.throws(() => style[0], {name:"InvalidStateError"});
  box.stamp = "분리";
  assert.strictEqual(iterator.next().done, true);
  assert.strictEqual(style.length, 0);
  assert.strictEqual(style.item(0), "");
  assert.strictEqual(style[0], undefined);
  assert.deepStrictEqual(Object.keys(style), []);
  box.stamp = "2";
  Object.assign(box,{margin:null});
  assert.strictEqual(style.length, expected.length-4);
  assert.strictEqual(style.margin, "");
  assert.strictEqual(style.item(2), "overflow-x");
});

test("내용 기기 픽셀 알림은 테두리 원점을 맞추고 선택한 크기가 바뀔 때만 보낸다", () => {
  const {context, first, values, frame} = observerSession();
  const css: number[] = [], physical: number[] = [], border: number[] = [];
  const make = (out: number[]) => new context.ResizeObserver(([entry]) => {
    out.push(entry.devicePixelContentBoxSize[0].inlineSize);
  });
  const a=make(css), b=make(physical), c=make(border);
  a.observe(first);
  b.observe(first, {box:"device-pixel-content-box"});
  c.observe(first, {box:"border-box"});
  assert.throws(() => b.observe(first, {box:"unknown" as ResizeObserverBoxOptions}));
  const value = values[0];
  Object.assign(value, {scale:2.625, rect:[0,0,32,49], content:[3,1,10,31]});
  frame(1);
  frame(2);
  value.rect[0] = 2;
  frame(3);
  frame(4);
  assert.deepStrictEqual(css, [26]);
  assert.deepStrictEqual(border, [26]);
  assert.deepStrictEqual(physical, [26,27]);
  Object.assign(value,{scale:3});
  frame(5);
  assert.deepStrictEqual(physical, [26,27,30]);
  b.observe(first,{box:"content-box"});
  frame(6);
  assert.deepStrictEqual(physical, [26,27,30,30]);
  value.stamp = "분리";
  frame(7);
  frame(8);
  assert.deepStrictEqual(physical, [26,27,30,30,0]);
  value.stamp = "2";
  frame(9);
  assert.deepStrictEqual(css, [26,0,30]);
  assert.deepStrictEqual(border, [26,0,30]);
  assert.deepStrictEqual(physical, [26,27,30,30,0,30]);
});

test("지정 루트의 안쪽 경계와 여백은 바깥 창을 무시하고 같은 제출 장면만 읽는다", () => {
  const {context, first, second, values, frame} = observerSession();
  Object.assign(values[0], {rect:[-80,0,100,60], "border-width":[2,4,2,4], "overflow-x":"hidden","overflow-y":"hidden"});
  Object.assign(values[1], {rect:[-90,4,40,20], clip:[0,0,20,40], stamp:"2"});
  const watch = (root: Element | Document | null, rootMargin = "0px") => {
    const observer = new context.IntersectionObserver(() => {}, {root,rootMargin,threshold:[0,0.5,1]});
    observer.observe(second);
    return observer;
  };
  const visible = watch(null), doc = watch(context.document);
  const local = watch(first), expanded = watch(first, "0px 0px 0px 20%");
  const self = watch(second);
  frame(1);
  for(const observer of [visible,doc,local,expanded,self]) assert.deepStrictEqual(observer.takeRecords(), []);
  values[0].stamp = "2";
  frame(2);
  assert.strictEqual(visible.takeRecords()[0].isIntersecting, false);
  assert.strictEqual(doc.takeRecords()[0].isIntersecting, false);
  const [entry] = local.takeRecords();
  assert.strictEqual(entry.rootBounds!.x, -76);
  assert.strictEqual(entry.rootBounds!.width, 92);
  assert.ok(Math.abs(entry.intersectionRatio - (26/40)) < 0.005);
  assert.strictEqual(expanded.takeRecords()[0].intersectionRatio, 1);
  const [empty] = self.takeRecords();
  assert.strictEqual(empty.boundingClientRect.width, 0);
  assert.strictEqual(empty.rootBounds!.width, 0);
  assert.strictEqual(empty.isIntersecting, false);
  frame(3);
  assert.deepStrictEqual(local.takeRecords(), []);
  values[0].stamp = "대기";
  frame(4);
  assert.deepStrictEqual(local.takeRecords(), []);
  values[0].stamp = "분리";
  frame(5);
  assert.strictEqual(local.takeRecords()[0].isIntersecting, false);
  values[0].stamp = "2";
  frame(6);
  assert.strictEqual(local.takeRecords()[0].isIntersecting, true);
});

test("스크롤 여백은 각 창에 적용하고 보고하는 루트 경계는 그대로 둔다", () => {
  const {context, first, second, values, frame} = observerSession();
  Object.assign(values[0], {rect:[8,8,96,64], "overflow-x":"hidden","overflow-y":"hidden"});
  Object.assign(values[1], {rect:[-24,8,120,80], clip:[8,8,104,72]});
  const watch = (root: Element | Document | null, scrollMargin: string, rootMargin = "0px") => {
    const observer = new context.IntersectionObserver(() => {}, {root,scrollMargin,rootMargin,threshold:[0,0.5,0.75,1]});
    observer.observe(second);
    return observer;
  };
  const local = watch(first,"8px","4px"), doc = watch(context.document,"16px");
  const none = watch(null,"0%"), shrink = watch(first,"-8px");
  assert.strictEqual(local.scrollMargin, "8px 8px 8px 8px");
  assert.strictEqual(none.scrollMargin, "0px 0px 0px 0px");
  assert.throws(() => watch(first,"1000001px"));
  assert.throws(() => watch(first,"auto"));
  const getter=Object.getOwnPropertyDescriptor(context.IntersectionObserver.prototype,"scrollMargin")!.get!;
  assert.throws(() => getter.call({}));
  values[0].stamp = "대기";
  frame(1);
  assert.deepStrictEqual(doc.takeRecords(), []);
  values[0].stamp = "1";
  frame(2);
  const [entry]=local.takeRecords();
  assert.deepStrictEqual([entry.rootBounds!.x,entry.rootBounds!.width], [4,104]);
  assert.deepStrictEqual([entry.intersectionRect.x,entry.intersectionRect.width], [-4,100]);
  const [view]=doc.takeRecords();
  assert.strictEqual(view.intersectionRect.x, -8);
  assert.strictEqual(view.rootBounds!.x, 0);
  assert.strictEqual(none.takeRecords()[0].intersectionRect.x, 8);
  assert.ok(Math.abs(shrink.takeRecords()[0].intersectionRatio - (0.4)) < 0.005);
  Object.assign(values[0], {"overflow-x":"clip","overflow-y":"clip"});
  frame(3);
  assert.strictEqual(doc.takeRecords()[0].intersectionRect.x, 8);
  doc.disconnect();
  local.disconnect();
  none.disconnect();
  shrink.disconnect();
});

test("10% 경계는 단정밀도 비율과 임계값으로 비교한다", () => {
  const {context,frame,timers,values,first} = observerSession();
  const result: number[] = [], counts: number[] = [];
  const obs = new context.IntersectionObserver(entries => {
    result.push(...entries.map(row => row.intersectionRatio));
  }, {threshold: 0.1000000018});
  obs.observe(first);
  for (const x of [89,90,91,90,89]) {
    values[0].rect = [x,0,100,20];
    frame(counts.length + 1);
    while (timers.length) timers.shift()!();
    counts.push(result.length);
  }
  assert.deepStrictEqual(counts, [1,1,2,3,3]);
  assert.deepStrictEqual(result, [0.11,0.09,0.1].map(Math.fround));
  obs.disconnect();
});

test("임계값을 한 번 읽고 매번 새 동결 목록으로 노출한다", () => {
  const {context} = observerSession();
  let reads = 0;
  const options = {threshold: {
    get [Symbol.iterator]() {
      reads++;
      return function* () {yield 0.2;yield 1.000000001;yield 0.2;};
    }
  }};
  const watch = new context.IntersectionObserver(() => {}, options as unknown as IntersectionObserverInit);
  assert.strictEqual(reads, 1);
  assert.deepStrictEqual(watch.thresholds, [0.2,0.2,1].map(Math.fround));
  assert.notStrictEqual(watch.thresholds, watch.thresholds);
  assert.strictEqual(Object.isFrozen(watch.thresholds), true);
  assert.throws(() => new context.IntersectionObserver(() => {}, {delay:1} as IntersectionObserverInit));
  assert.throws(() => new context.IntersectionObserver(() => {}, {trackVisibility:true} as IntersectionObserverInit));
});
