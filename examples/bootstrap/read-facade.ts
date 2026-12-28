import { readFileSync } from "node:fs";

// C++가 이어 붙인 것과 같은 순서로 내부 JS 조각을 읽는다.
export function readFacade() {
  const source = (name: string) => readFileSync("../../native/v8/src/" + name, "utf8")
    .replace(/^R"SPINONJS\(/, "")
    .replace(/\)SPINONJS"\s*$/, "");
  return source("spinon_dom_facade.inc").replace(
    /\)SPINONJS"\n((?:#include "spinon_dom_[a-z_]+\.inc"\n)+)R"SPINONJS\(/g,
    (_, includes: string) => Array.from(includes.matchAll(/"([^"]+)"/g), m => source(m[1])).join("\n"),
  );
}
