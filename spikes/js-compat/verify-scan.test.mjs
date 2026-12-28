import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { costs, repeats, verify } from './verify-scan.mjs';

const root = new URL('../../spec/internal/evidence/s03-repeat-scan-2026-12-29/',import.meta.url);
const load = file=>readFileSync(new URL(file,root),'utf8');

test('재실행한 분포와 원본의 시간 단위, 입력 순서와 빌드 쌍을 검사한다',()=>{
  const summary = verify(load);
  assert.deepEqual(summary,JSON.parse(load('summary.json')));
  const probes = JSON.parse(load('separation/binary-checks.json')).filter(r=>r.name==='probe');
  const hashes = load('candidate.sha256');
  for (const p of ['android','ios']) {
    assert.ok(hashes.includes(probes.find(r=>r.platform===p).sha256+'  '+p+'-session'));
  }
  assert.equal(summary.ios.candidate.full.cpu.n,36);
  assert.equal(summary.ios.candidate.full.delay.p50,null);
  assert.equal(summary.android.base.release.delay.n,3);
  for (const [name,from] of [
    ['android-base-3.log','android-base-2.log'], ['candidate.sha256','base.sha256'],
    ['ios-candidate-2.log','ios-repeat.log'], ['starts.txt','base.sha256'],
  ]) {
    assert.throws(()=>verify(file=>load(file===name?from:file)),assert.AssertionError);
  }
});

for (const p of ['android','ios']) {
  test(p+' 회수 단계가 바뀌거나 누락된 검사를 거부한다',()=>{
    const raw = load(p+'-candidate-1.log');
    for (const [row,key,value] of [
      [1,'status','1'], [3,'owner_tid','0'], [5,'document_revision','131'],
      [7,'render_tree_revision','129'], [9,'document_collection_deferred','1'],
      [11,'document_collection_poisoned','1'], [13,'document_collection_error','unknown'],
      [15,'document_collection_scans','7'], [17,'document_collection_empty_handles','1'],
      [27,'document_collection_live_handles','2'], [29,'document_nodes','1'],
      [31,'document_string_units','1'], [53,'document_nodes','1'],
      [55,'document_collection_scanned_handles','1'],
    ]) {
      const lines = raw.trimEnd().split('\n');
      const replacement = lines[row].replace(new RegExp(' '+key+'=\\S+'),' '+key+'='+value);
      assert.notEqual(lines[row],replacement);
      lines[row] = replacement;
      assert.throws(()=>costs(lines.join('\n'),p),assert.AssertionError,key);
    }
    for (const changed of [raw.replace(/^scan_ns \d+/,'scan_ns -1'),
      raw.replace(/^scan_ns \d+ \d+/,'scan_ns 1000 -1'), raw.replace(/^scan_ns .*\n/,'')]) {
      assert.throws(()=>costs(changed,p),assert.AssertionError);
    }
    const repeat = load(p+'-repeat.log');
    for (const changed of [repeat.replace('hits=1024','hits=1023'), repeat.replace('repeat 64','repeat 1'),
      repeat.replace('document_nodes=0','document_nodes=3'),repeat.replace('seq=3073','seq=3072')]) {
      assert.throws(()=>repeats(changed),assert.AssertionError);
    }
  });
}
