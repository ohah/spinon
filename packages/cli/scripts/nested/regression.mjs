import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';

const root=process.argv[2],read=(...p)=>readFileSync(join(root,...p),'utf8');
const json=(...p)=>JSON.parse(read(...p));
const buttons=rows=>rows.filter(r=>r.role.endsWith('Button')).map(r=>r.label);
for(const p of ['android','ios']){
  const before=f=>json('before',p,f+'.json');
  assert.deepEqual(buttons(before('start').rows),['교체 시작','처음','끝']);
  const scroll=before('motion').map(s=>s.scroll[1]);
  assert.equal(scroll[0],0);
  assert.ok(scroll.some(n=>n>0));
  assert.equal(before('changed').scene.scroll[1],p==='ios'?546:200);
  const steps=json('touch',p,'steps.json');
  assert.deepEqual(steps.map(r=>r.action),['start','pan','replace','fresh','removed']);
  for(const [index,s] of steps.entries()){
    assert.equal(s.label,index<2?'호출 0 0 0':index===2?'호출 1 0 0':'호출 1 0 1');
    assert.equal(s.target,index<2?'대상 0':'대상 81');
    assert.equal(s.button,index<2?'처음':'최종');
    assert.deepEqual(s.frame,steps[0].frame);
  }
}
assert.equal(read('touch','ios.txt').trim(),'SPINON_TOUCH 처음 다중접촉=0\nSPINON_TOUCH 최종 정상=1');
assert.equal(read('touch','android.txt').trim(),
  'INSTRUMENTATION_RESULT: observation=시작=0 0+ 2+ 3+ 2- 1- 이동취소=0 0+ 3+ 1- 직접취소=0 0+ 261+ 262+ 1+ 1- 다중접촉=0\nINSTRUMENTATION_CODE: 0');

// 세 번째 동작은 같은 점에서 시작한다. 두 번째 줄에서 처음으로 방향이 생긴다.
for(const [dir,after] of [['e06Probe',false],['e06AfterTrace',true]]){
  const groups=[];
  for(const line of read('trace',dir,'moves.txt').trim().split('\n')){
    const [word,...fields]=line.split(' ');
    assert.equal(word,'drag');
    const [begin,...row]=fields.map(Number);
    if(begin)groups.push([]);
    groups.at(-1).push(row);
  }
  assert.equal(groups.length,4);
  const scene=name=>json('trace',dir,name+'.json').scene;
  const target=scene('partial-last').nodes.filter(n=>n.tag==='div')[2].node;
  assert.deepEqual(groups[2][0].slice(0,6),[555,1157,0,0,after?-1:0,after?0:1]);
  assert.deepEqual(groups[2][1].slice(0,6),[555,1157,0,24,after?target:0,1]);
  assert.equal(scene('inner').scroll[1],after?0:546);
  assert.equal(scene('outer').scroll[1],546);
  if(after)assert.deepEqual(groups[3][1].slice(0,6),[555,1157,0,24,0,1]);
}
console.log('교체 전 이동, 방향 없는 시작, 두 플랫폼 탭·취소 대조 통과');
