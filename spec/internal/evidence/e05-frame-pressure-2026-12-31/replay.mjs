// JS 스레드가 멈춘 사이 C에서 보낸 신호와 명령을 각각 계산한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {decodeScheduler} from '../../../../packages/cli/src/inspect-scheduler.mjs';

const phases=[
  ['full',2,1,0,2,1],
  ['paused',2,1,1,3,0],
  ['resumed',258,256,1,3,1],
  ['after',258,256,1,3,0],
];
const sources=['script','modules','external','presented','button','text','viewport','style','snapshot'];
const zero={accepted:0,removed:0,failed:0,full:0};
function verify(lines,policy){
  const weighted=policy==='weighted';
  for(const [i,[step,accepted,replaced,discarded,rejected,pending]] of phases.entries()){
    const prefix='stats '+step+' ';
    assert.ok(lines[i].startsWith(prefix));
    const raw=JSON.parse(lines[i].slice(prefix.length));
    const report=decodeScheduler([weighted,raw]);
    const done=step==='after';
    const commands=Object.fromEntries(sources.map(name=>[name,zero]));
    // 준비와 차단 둘, 일반 명령 64개, 마지막 검사 한 건. 용량 초과 한 건은 별도다.
    commands.script={accepted:done?67:66,removed:done?67:2,full:1,failed:0};
    assert.deepEqual(report,{
      version:'0.1.0-draft',policy:weighted?'weighted-8-4-1-fifo':'strict-priority-fifo',
      capacity:64,peak:64,depth:[0,done?0:64,0],stopped:false,commands,
      selected:{timer:0,frame:Number(done),network:0,settings:0},
      frameSignals:{accepted,replaced,discarded,rejected,pending},
    });
  }
  assert.equal(lines[4],'policy='+policy+' js=64,frame sample=positive full=1 cancel=0 blocker=-8');
}

for(const os of ['ios','android']){
  const rows=readFileSync(new URL(os+'.log',import.meta.url),'utf8').trimEnd().split(/\r?\n/);
  assert.equal(rows.length,50);
  for(let i=0;i<10;i++)verify(rows.slice(5*i,5*i+5),i%2?'weighted':'strict');
  // 합계를 보존해도 교체와 폐기를 바꾸거나 거절 횟수를 빼면 잘못된 기록이다.
  for(const change of [r=>r.rejected--,r=>{r.discarded++;r.replaced--;},r=>r.pending=0]){
    const copy=rows.slice(0,5),prefix='stats resumed ';
    const sample=JSON.parse(copy[2].slice(prefix.length));
    change(sample.frameSignals);
    copy[2]=prefix+JSON.stringify(sample);
    assert.throws(()=>verify(copy,'strict'),assert.AssertionError);
  }
  console.log(os,'strict=5 weighted=5');
}
