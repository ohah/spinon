import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { createContext,runInContext } from 'node:vm';

const read=path=>readFileSync(new URL(path,import.meta.url),'utf8');
const raw=read('../../native/v8/src/spinon_user_timing.inc').trim();
const source=raw.slice('R"SPINONJS('.length,-')SPINONJS"'.length);
const expected=JSON.parse(read('../../spec/internal/evidence/j08-user-timing-2026-12-28/chrome.json'));

function session() {
  const context=createContext({});
  const run=code=>runInContext(code,context);
  run(`class DOMException extends Error {
    constructor(message,name) { super(message); this.name=name; }
  }
  let stamp=0;
  const performance={now:()=>++stamp};`);
  run(source);
  return run;
}

test('모바일에 포함하는 사용자 시간 코드가 Chrome 기준 입력을 처리한다',()=>{
  const run=session();
  assert.equal(expected.length,34);
  const actual=run(read('user-timing.js'));
  assert.deepEqual(JSON.parse(JSON.stringify(actual)),expected);
});

test('입력 한도, 삭제와 재진입 중의 실패는 다른 기록을 지우지 않는다',()=>{
  const run=session();
  run(`for (let i=0;i<1023;i++) performance.mark('기존');`);
  assert.throws(()=>run(`performance.mark('외부',{get detail() {
    performance.mark('내부'); return null;
  }})`),{name:'QuotaExceededError',code:22});
  assert.equal(run('performance.getEntries().length'),1024);
  assert.equal(run('performance.getEntriesByName("내부").length'),1);
  assert.equal(run('performance.getEntriesByName("외부").length'),0);
  run('performance.clearMarks("기존")');
  assert.equal(run('performance.mark("복구",{detail:{list:[1]}}).detail.list[0]'),1);
  assert.throws(()=>run('performance.measure("오류",{start:1,detail:Array(129)})'),{name:'QuotaExceededError'});
  assert.equal(run('performance.getEntries().length'),2);
  assert.equal(session()('performance.getEntries().length'),0);
});
