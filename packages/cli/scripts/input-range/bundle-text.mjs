import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { observeRangeText } from "../../../../examples/bootstrap/range-text.fixture.mjs";

const [out] = process.argv.slice(2);
assert.ok(out, "모바일 세션에서 실행할 파일 이름이 필요합니다");
const oracle = new URL("../../../../spec/internal/evidence/u06-range-text-2026-12-31/chrome.json", import.meta.url);
const { observation } = JSON.parse(readFileSync(oracle, "utf8"));
assert.equal(observation.results.length, 51);

function compare(actual, expected) {
  function check(name, value, reference) {
    if (JSON.stringify(value) !== JSON.stringify(reference)) {
      throw Error(name + " " + JSON.stringify(value) + " / " + JSON.stringify(reference));
    }
  }
  check("메서드", actual.method, expected.method);
  check("수신자", actual.receiver, expected.receiver);
  for (const key of ["emptyValue", "sameLine", "cleared"]) check(key, actual[key], expected[key]);
  check("관찰 수", actual.results.length, expected.results.length);
  expected.results.forEach((row, i) => check(row[0], actual.results[i], row));
}

writeFileSync(out, `(${compare})((${observeRangeText})(), ${JSON.stringify(observation)});\n`, { flag: "wx" });
