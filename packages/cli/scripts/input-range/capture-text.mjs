import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {observeRangeText} from '../../../../examples/bootstrap/range-text.fixture.mjs';
import {captureInput} from './capture-helpers.mjs';

const [out]=process.argv.slice(2);
assert.ok(out);
const captureResult=await captureInput(observeRangeText);
const {method,results}=captureResult.observation;
assert.equal(method[0],1);
assert.equal(results[0][1],'ok');
assert.equal(new Set(results.map(row=>row[0])).size,results.length);
writeFileSync(out,JSON.stringify(captureResult,null,2)+'\n',{flag:'wx'});
console.log(captureResult.product,results.length,'개 범위 교체 관찰');
