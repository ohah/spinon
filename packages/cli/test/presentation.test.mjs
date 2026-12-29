import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {analyze} from '../scripts/guard/presentation/analyze.mjs';

const base=new URL('../../../spec/internal/evidence/s08-web-presentation-2026-12-30/',import.meta.url);
const read=key=>JSON.parse(readFileSync(new URL(key+'.json',base),'utf8'));
const sample=read('vite-react-default');
const get=test=>structuredClone(sample.sessions.find(s=>s.test===test));
const trace=(s,name)=>s.trace.filter(e=>e.name===name).sort((a,b)=>a.ts-b.ts);
const start=s=>trace(s,'AnimationFrame').find(e=>e.ph==='b');
const shown=s=>trace(s,'AnimationFrame::Presentation').find(e=>e.args.id===start(s).args.id);
const timing=(s,type)=>trace(s,'EventTiming').find(e=>e.args.data?.type===type);
function reject(name,mutate){
  const s=get(name);
  analyze(s,'default');
  mutate(s);
  assert.throws(()=>analyze(s,'default'),{name:'AssertionError'});
}

test('표시 기록의 누락, 출처, 흐름, 선택한 장면과 스레드를 구별한다',()=>{
  for(const change of [
    s=>s.dataLossOccurred=true,
    s=>s.trace.splice(s.trace.indexOf(shown(s)),1),
    s=>s.trace.push(structuredClone(shown(s))),
    s=>shown(s).args.begin_frame_id.sequence_number=0,
    s=>shown(s).args.begin_frame_id.source_id++,
    s=>shown(s).args.id='0000000000000000',
    s=>shown(s).tid++,
    s=>shown(s).pid++,
    s=>trace(s,'DrawFrame')[0].args.layerTreeId++,
    s=>trace(s,'DrawFrame')[0].args.frameSeqId++,
    s=>trace(s,'AnimationFrame').find(e=>e.ph==='f').ts++,
    s=>trace(s,'spinon.scene.2')[0].args.data.navigationId='1'.repeat(32),
    s=>trace(s,'spinon.send.1')[0].ts=shown(s).ts,
    s=>trace(s,'spinon.count.1')[0].ts=shown(s).ts,
    s=>trace(s,'EventTiming').find(e=>e.ph==='e'&&e.id===timing(s,'click').id).ts++,
  ])reject('tap',change);
});

test('포인터와 실제 노드, 전파 중단, 추가 요청 거부와 호출 수를 바꿀 수 없다',()=>{
  reject('tap',s=>s.events[0].trusted=false);
  reject('tap',s=>s.requests[2].rejection=null);
  reject('pan',s=>s.requests[1].command.touchPoints[0].y=150);
  reject('cancel',s=>s.events.push(s.events[0]));
  reject('cancel',s=>s.requests[3].view.count=1);
  reject('multi',s=>s.events[1].pointer=2);
  reject('multi',s=>s.trace.splice(s.trace.indexOf(timing(s,'pointerup')),1));
  reject('detached',s=>s.requests[0].targets.span=s.initial.span);
  reject('switch',s=>s.events[2].after=true);
  reject('switch',s=>s.count=1);
  reject('switch',s=>timing(s,'click').args.data.nodeId=s.initial.span);
  reject('switch',s=>timing(s,'pointerdown').args.data.frame='F'.repeat(32));
  reject('switch',s=>trace(s,'EventDispatch').find(e=>e.args.data.type==='click').dur=0);
});

test('번호 불일치와 추가 그리기는 정확한 대응에서 제외하고 클릭 자체의 표시와 구별한다',()=>{
  const {inputs,click}=analyze(get('switch'),'default');
  assert.deepEqual(inputs.map(i=>i.status),['different','exact','exact']);
  assert.equal(click.after,false);
  assert.equal(click.changed,false);
  const pan=read('vite-vue-default').sessions.find(s=>s.test==='pan');
  const input=analyze(pan,'default').inputs.at(-1);
  assert.equal(input.status,'intervening');
  assert.deepEqual(input.extra.draws,[132]);
});
