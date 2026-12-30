import assert from "node:assert/strict";
import {writeFileSync} from "node:fs";
import {observeInputProperties} from "../../../../examples/bootstrap/input-properties.fixture.mjs";
import {captureInput} from "../input-range/capture-helpers.mjs";

const [out] = process.argv.slice(2);
assert.ok(out);
const result = await captureInput(observeInputProperties);
const {descriptors, cases} = result.observation;
assert.equal(descriptors.length, 29);
assert.equal(new Set(cases.map(row => row[0] + "/" + row[1])).size, cases.length);
writeFileSync(out, JSON.stringify(result) + "\n", {flag:"wx"});
console.log(result.product, descriptors.length, "개 프로퍼티", cases.length, "개 변환");
