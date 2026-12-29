// 이 문서의 버튼 순서와 단계별 입력을 기준으로 선택과 제출을 각각 확인한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {verifyTaps} from './verify-taps.mjs';

const order=['A','B','C','D','E','L','R'];
const clicks='ABCDLAB';
const phases=[0,4,6,7];
const pressedAt=[1,1,1,1,5,5,7];
const id=n=>Number.isSafeInteger(n)&&n>0;

function check(steps) {
  const first=steps[0];
  const buttons=first.frames?.buttons;
  assert(Array.isArray(buttons)&&buttons.length===order.length&&buttons.every(id));
  assert.equal(new Set(buttons).size,order.length);
  assert.deepEqual(first.buttons.map(b=>b.label),order);
  const initial=first.scene.sceneKey;
  assert([initial.document,initial.render,initial.sequence,initial.generation].every(id));
  const expected=[[1,1]];
  for(const [i,label] of Array.from(clicks).entries()) {
    expected.push([1,i+2,pressedAt[i],i+1,initial.sequence+i,initial.generation,
      initial.document+i,initial.render+i,buttons[order.indexOf(label)]]);
  }
  assert.equal(steps.length,phases.length);
  for(const [i,{scene,frames,labels}] of steps.entries()){
    const n=phases[i];
    assert.deepEqual(labels,[clicks.slice(0,n)||'시작']);
    assert.equal(scene.frame,n+1);
    assert.equal(scene.scheduler.commands.presented.accepted,n);
    assert.deepEqual(scene.sceneKey,{...initial,
      sequence:initial.sequence+n,document:initial.document+n,render:initial.render+n});
    assert.deepEqual(frames,{buttons,trace:[Number(scene.pid),false,expected.slice(0,n+1)]});
  }
}

export function verifyFrames(folder,bundler,profile,platform) {
  verifyTaps(folder,bundler,profile,platform);
  const {steps}=JSON.parse(readFileSync(join(folder,'run.json')));
  check(steps);
  const changes=[
    s=>{s[2].frames.trace[0]++;},
    s=>{s[3].frames.trace[1]=true;},
    s=>{s[1].frames.trace[2].splice(2,1);},
    s=>{s[2].frames.trace[2][3]=s[2].frames.trace[2][2];},
    s=>{s[1].frames.buttons.reverse();},
    s=>{s[0].frames.buttons[0]=s[0].frames.buttons[1];},
    s=>{s[3].scene.sceneKey.render++;},
    s=>{s[2].scene.sceneKey.sequence++;},
    s=>{s[3].frames.trace[2][7][8]=s[3].frames.buttons[0];},
  ];
  // 표면 세대·프레임, 두 순번, 소비 장면, 문서 세대·두 버전과 노드를 하나씩 바꾼다.
  for(let i=0;i<9;i++)changes.push(s=>{s[1].frames.trace[2][3][i]++;});
  for(const change of changes){
    const copy=structuredClone(steps);
    change(copy);
    assert.throws(()=>check(copy),assert.AssertionError);
  }
  console.log(platform,profile,bundler,'제출 8회, 선택 7건, 변형',changes.length,'건 거절');
}

if(process.argv[1]===fileURLToPath(import.meta.url)){
  assert.equal(process.argv.length,3);
  for(const platform of ['android','ios']){
    const off=join(process.argv[2],'off',platform);
    verifyTaps(off,'vite','weighted',platform);
    const record=JSON.parse(readFileSync(join(off,'run.json')));
    assert(record.steps.every(s=>!Object.hasOwn(s,'frames')));
  }
  for(const platform of ['android','ios'])for(const profile of ['strict','weighted']){
    for(const bundler of ['vite','rspack']){
      verifyFrames(join(process.argv[2],platform,profile+'-'+bundler),bundler,profile,platform);
    }
  }
}
