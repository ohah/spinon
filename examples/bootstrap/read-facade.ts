import { readFileSync } from "node:fs";

// C++와 같이 포함한 파일 안의 지시문도 펼치고 문자열 사이에 공백을 추가하지 않는다.
export function readFacade(): string {
  const active = new Set<string>();

  function source(name: string): string {
    if (active.has(name)) throw new Error("DOM 조각의 순환 참조 " + name);
    active.add(name);
    const file = new URL("../../native/v8/src/" + name, import.meta.url);
    const text = readFileSync(file, "utf8").replace(/\r\n/g, "\n");
    const literal = text.match(/^R"SPINONJS\(([\s\S]*)\)SPINONJS"\s*$/);
    if (!literal) throw new Error("DOM 문자열 구분자 오류 " + name);
    const body = literal[1].replace(
      /\)SPINONJS"\n((?:#include "spinon_dom_[a-z_]+\.inc"\n)+)R"SPINONJS\(/g,
      (_, includes: string) => Array.from(includes.matchAll(/"([^"]+)"/g), m => source(m[1])).join(""),
    );
    if (body.includes(')SPINONJS"')) throw new Error("지원하지 않는 DOM 포함 구문 " + name);
    active.delete(name);
    return body;
  }

  return source("spinon_dom_facade.inc");
}
