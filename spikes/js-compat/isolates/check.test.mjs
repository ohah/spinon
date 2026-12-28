import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';
import {check, inspect} from './check.mjs';

const root=new URL('../../../spec/internal/evidence/e05-isolates-2026-12-29/',import.meta.url);
const load=file=>JSON.parse(readFileSync(new URL(file+'.json',root)));

test('20개 프로세스의 순서와 시각을 다시 집계한다',()=>{
  assert.deepEqual(inspect(fileURLToPath(root)),load('results'));
});

const faults=[
  ['실행기 표기 변경',r=>r.mode='other'],
  ['두 번째 Isolate 이전',r=>r.owners[1]++],
  ['콜백의 스레드 이전',r=>r.events[33][2]++],
  ['해제 소유자 변경',r=>r.freed[0]++],
  ['제어 스레드에서 실행',r=>r.control=r.owners[0]],
  ['이전 전역 재사용',r=>r.events[36][1]=19],
  ['두 큐의 처리 순서 변경',r=>r.events.splice(0,2,r.events[1],r.events[0]),'shared'],
  ['이전 콜백 재호출',r=>r.events[18][1]--],
  ['취소 오류 누락',r=>r.terminated=0],
  ['작업 재개 누락',r=>r.events.splice(34,1)],
  ['취소보다 늦은 별도 실행',r=>r.finished=r.cancel,'dedicated'],
  ['긴 작업 반환 전 공유 실행',r=>r.events[33][3]=r.returned-1,'shared'],
  ['대기 시간 단축',r=>r.cancel=r.queued+100],
  ['작업 시간 역전',r=>r.finished=r.queued-1],
  ['상주 크기 누락',r=>r.rss[1]=0],
];

for(const [label,change,only] of faults){
  test(label+' 거부',()=>{
    for(const mode of only?[only]:['dedicated','shared']){
      const run=load('android-'+mode+'-1');
      change(run);
      assert.throws(()=>check(run,mode),assert.AssertionError);
    }
  });
}
