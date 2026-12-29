// XCTest의 성공 여부와 실제 클릭·타이머·프레임 수를 따로 확인한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';

const [root]=process.argv.slice(2);
const bytes=(dir,name)=>readFileSync(join(root,dir,name));
function steps(dir,cycles,last){
  const run=JSON.parse(bytes(dir,'run.json'));
  assert.equal(run.platform,'ios');
  assert.equal(run.exit,0);
  assert.equal(run.restored,true);
  const rows=run.steps.filter(s=>s.stage==='cycle');
  assert.equal(rows.length,cycles);
  for(const [i,{screens}] of rows.entries()){
    assert.deepEqual(screens.map(s=>s.phase),['wide','pressed','active','portrait']);
    for(const [index,screen] of screens.entries()){
      const n=index===0?4*i:i===cycles-1?last:4*(i+1);
      assert.deepEqual(screen.labels.filter(s=>s.startsWith('입력 ')),['입력 '+[n,n,n].join(' ')]);
    }
  }
  return run;
}

function trace(dir,cycles,delivered){
  const rows=bytes(dir,'trace.txt').toString().trim().split('\n').map(line=>{
    const [stamp,type,...args]=line.split(' ');
    assert.ok(Number.isFinite(+stamp)&&args.length===4&&args.every(v=>/^\d+$/.test(v)));
    return {stamp:+stamp,type,args:args.map(Number)};
  });
  const matching=type=>rows.filter(v=>v.type===type);
  assert.equal(matching('begin').length,4*cycles);
  const taps=matching('end');
  assert.equal(taps.length,4*cycles);
  const last=rows.slice(rows.indexOf(matching('begin').at(-4)));
  const sends=last.filter(v=>v.type==='send');
  assert.equal(sends.length,delivered);
  assert.ok(sends.every(({args})=>args[2]===0));
  assert.ok(!last.some(v=>['reject','retry','cancel'].includes(v.type)));
  assert.ok(taps.at(-1).stamp<sends.at(dir==='observed'?1:0).stamp);
  if(dir==='observed'){
    assert.equal(taps.at(-2).args[2],0);
    assert.equal(taps.at(-2).args[3],0);
    assert.equal(taps.at(-1).args[3],taps.at(-1).args[1]);
  }else{
    const first=last.find(v=>v.type==='dispatch');
    assert.ok(sends[0].stamp-first.stamp>=0.275);
    assert.deepEqual(sends.map(v=>v.args.slice(0,2)),Array.from({length:delivered},(_,i)=>[3,3+i]));
  }
}

// 실패한 장시간 실행과 한 방향에서 묶음 입력을 보낸 진단은 별도 표본이다.
steps('long',25,99);
const stress=steps('repeated',1,192);
assert.equal(stress.steps.at(-1).stage,'build-error');
assert.ok(stress.steps.at(-1).screens[0].labels.includes('입력 192 192 192'));
const traces=bytes('repeated','trace.txt').toString().trim().split('\n').map(s=>s.split(' ')[1]);
for(const event of ['begin','end','send'])assert.equal(traces.filter(k=>k===event).length,192);
steps('first',2,7);
steps('observed',8,31);
trace('observed',8,3);
steps('before',1,2);
trace('before',1,2);
const fixed=steps('after',1,4);
trace('after',1,4);
assert.deepEqual(fixed.steps.map(s=>s.stage),['initial','cycle','build-error','fixed','reloaded','tap']);
assert.deepEqual(fixed.events.filter(s=>s.type.endsWith('-error')).map(s=>s.type),['build-error','runtime-error']);
assert.ok(fixed.steps.at(-1).screens[0].labels.includes('입력 1 1 1'));
for(const name of ['initial','end','recovered'])
  assert.equal(bytes('after',name+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
console.log('iOS 누적 입력 7/8, 31/32, 99/100, 별도 진단 192/192와 지연 시 변경 전 2/4, 변경 후 4/4 및 복구 확인');
