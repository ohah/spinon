import assert from "node:assert/strict";
import {constants, createContext, runInContext} from "node:vm";
import {readFacade} from "./read-facade.ts";

// 속성의 원문만 저장한다. 프로퍼티의 형식과 변환은 전부 제품 코드에서 계산한다.
export function documentContext(namespace = "http://www.w3.org/1999/xhtml", name = "input") {
  const wrappers = new Map<number, object>();
  const nodes = new Map<number, {name:string, namespace:string, attrs:Map<string, string>, parent?:number}>();
  const attrs = new Map<string, string>();
  nodes.set(1, {name, namespace, attrs});
  const api = {
    getNodeWrapper(id:number) { return wrappers.get(id); },
    registerNodeWrapper(id:number, node:object) { wrappers.set(id, node); return true; },
    unregisterNodeWrapper(id:number) { return wrappers.delete(id); },
    readDocument(kind:number, id:number, index:number, name:string) {
      const field = nodes.get(id)!;
      switch (kind) {
        case 1: return {value:1, text:field.name.toUpperCase()};
        case 2: return {exists:field.parent !== undefined, value:field.parent};
        case 3: return {value:[...nodes.values()].filter(node=>node.parent===id).length};
        case 4: {
          const value = id === 0 && index === 0 ? 1 :
            [...nodes].filter(([,node])=>node.parent===id)[index]?.[0];
          return {exists:value!==undefined,value};
        }
        // 분리한 단일 컨트롤만 대체한다. fieldset 상속은 기기용 문서에서 확인한다.
        case 9:
          assert.equal(index,2);
          assert.equal(name,":disabled");
          return {exists:["button","input"].includes(field.name) && field.attrs.has("disabled")};
        case 7: return {exists:field.attrs.has(name), text:field.attrs.get(name)};
        case 13: return {text:JSON.stringify([field.name,...field.attrs.keys()])};
        case 8: case 14: return {value:nodes.size + 1};
        case 15: return {text:index === 0 ? field.namespace : field.name};
        default: throw Error("예상하지 않은 조회 " + kind);
      }
    },
    commitDocumentBatch(ops:any[]) {
      if (ops.length !== 1) assert.equal(ops[0].type,"createElement");
      for (const op of ops) {
        if (op.node === 1) throw Error("렌더러 소유");
        if (op.type === "createElement") {
          nodes.set(op.id, {name:op.name, namespace:op.namespace, attrs:new Map()});
        } else if (op.type === "setAttribute") {
          nodes.get(op.node)!.attrs.set(op.name, op.value);
        } else if (op.type === "removeAttribute") {
          nodes.get(op.node)!.attrs.delete(op.name);
        } else if (op.type === "append" || op.type === "insertBefore") {
          nodes.get(op.node)!.parent = op.parent;
        } else throw Error("예상하지 않은 변경");
      }
      return {changed:true};
    },
  };
  // 접근자의 this가 별도 프록시로 바뀌지 않도록 제품 V8과 같은 전역 객체를 쓴다.
  const context = createContext(constants.DONT_CONTEXTIFY);
  Object.assign(context, {performance,spinon:{__internal:api}});
  const run = (source:string) => runInContext(source, context);
  const install = run(readFacade());
  return {run, attrs, install};
}
