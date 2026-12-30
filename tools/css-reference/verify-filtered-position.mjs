// 원본 HTML과 브라우저 결과, 같은 입력을 사용한 Rust 검사 출력을 순서대로 대조한다.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
const path=new URL('../../spec/internal/evidence/c20-filtered-position-2026-12-30/',import.meta.url);
const read=name=>readFileSync(new URL(name,path),'utf8');
const chrome=JSON.parse(read('chrome.json'));
const source=readFileSync(new URL('../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/filtered_position.rs',import.meta.url),'utf8');
const fixed=JSON.parse(read('font/chrome.json'));
const font=readFileSync(new URL('../../tests/fixtures/resources/c15/Ahem.ttf',import.meta.url));
const fontSha256=createHash('sha256').update(font).digest('hex');
assert.equal(fontSha256,'b719ecb31c5b21fc573c03f6421c74ac63c271a5a3ff841e34f9705fb94b8448');
const html=chrome.html.replace('body { margin:0 }','body { margin:0; font-family:Ahem }');
assert.notEqual(html,chrome.html);
assert.deepEqual(fixed,{...chrome,html,fontSha256});
assert.equal(fixed.html,source.match(/const PAGE: &str = r#"([\s\S]+?)"#;/)[1]);
assert.equal(chrome.product,'Chrome/159.0.8154.113');
assert.equal(chrome.sha256,'e0c92936cb30387f11e6e008f8b488c32fdc806ca8b322ad3860b0c6eec2c468');
assert.match(read('before.log'),/cascade_failed.*Invalid rule: 'div:nth-child\(2 of .pick, #absent\)/);
assert.match(read('cli-before.log'),/null !== 65793/);
const rows=read('after.log').split('\n').filter(row=>row.startsWith('picks=')).map(row=>{
  const [,picks,first,last,odd,boxes]=row.match(/^picks="([a-e]*)" first=([a-e]?) last=([a-e]?) odd=([a-e]*) boxes=(\[.*\])$/);
  return {picks,first,last,odd,boxes:JSON.parse(boxes)};
});
assert.deepEqual(rows.map(row=>row.picks),['acde','abcde','abcd','','acde']);
assert.deepEqual(rows,chrome.rows);
assert.match(read('font/before.log'),/layout_failed.*paragraph 7/);
assert.match(read('font/before.log'),/test result: FAILED\. 0 passed; 1 failed/);
const observations=name=>read(name).split('\n').filter(s=>s.startsWith('picks='));
for(const name of ['font/without-system.log','font/runtime.log']){
  assert.deepEqual(observations(name),observations('after.log'));
  assert.match(read(name),/test result: ok\. 1 passed; 0 failed/);
}
assert.match(read('after.log'),/test result: ok. 1 passed; 0 failed/);
assert.match(read('scope.log'),/test result: ok. 2 passed; 0 failed/);
assert.match(read('cli.log'),/ℹ pass 18\nℹ fail 0/);
console.log('조건에 맞는 형제의 순번과 배치 5단계 일치');
