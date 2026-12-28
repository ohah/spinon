import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';

const path=name=>fileURLToPath(new URL(name,import.meta.url));
const read=file=>readFileSync(path(file),'utf8').trim();
const original=JSON.parse(read('initial/chrome.json'));
assert.equal(original.length,23);
const fail=read('initial/ios-differences.log').match(/ error=Error: (\[.*\]) host_document_changed=/);
assert.ok(fail);
const mismatches=JSON.parse(fail[1]);
assert.deepEqual(mismatches.map(([i,row])=>[i,row[0]]),
  [[7,'cleared'],[8,'block'],[13,'remove-short'],[17,'indices']]);
for (const [i,row] of mismatches) {
  assert.equal(original[i][0],row[0]);
  assert.notDeepEqual(original[i],row);
}
assert.match(read('initial/ios-bigint.log'),/TypeError: Do not know how to serialize a BigInt/);
for (const name of ['ios-declarations','ios-owner','android-owner']) {
  assert.equal(read(name+'.log'),'browser_apis=matched');
}
for(const bundler of ['vite','rspack']){
  for(const suffix of ['','-2.625','-3']){
    const {checks}=JSON.parse(read(bundler+'/chrome'+suffix+'.json'));
    assert.deepEqual(checks.slice(0,23),original);
    assert.deepEqual(checks[3][1],checks[4][1]);
    assert.deepEqual(checks.slice(23),[
      ['initial-live',true,'44px','44px','44px',44],
      ['read-only',true,'44px'],
      ['updated-live',true,'68px','68px','68px',68],
      ['restored-live',true,'44px','44px','44px',44],
    ]);
  }
}
execFileSync(process.execPath,[path('../../../../packages/cli/scripts/verify-dom.mjs'),
  path('.'),'inline'],{stdio:'inherit'});
