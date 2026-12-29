import assert from 'node:assert/strict';
import {one,positive,timeline} from './frames.mjs';
import {checkTargets} from './targets.mjs';

const kinds=new Set(['pointerdown','pointermove','pointerup','pointercancel','click']);
const reason=(frame,extra)=>extra.draws.length||extra.signals.length?'intervening':
  frame.sequence===frame.started?'exact':'different';
const pair=frame=>({id:frame.id,start:frame.started,presented:frame.sequence});

export function analyze(session,mode){
  const events=checkTargets(session,mode);
  const {test,frameId,requests}=session;
  assert.match(frameId,/^[0-9A-F]{32}$/);
  const {mark,marks,source,named,presented,unchanged,intervening}=timeline(session);
  const frames=[],scenes=[];
  for(const [i,{view,command,targets}] of requests.entries()){
    const revision=i+1;
    const marker=mark('scene.'+revision);
    const frame=presented(marker);
    if(i){
      assert.ok(frames[i-1].sequence<frame.started,'장면 순번');
      assert.ok(mark('send.'+i).ts<frame.begin,'앞선 입력 순서');
    }
    frames.push(frame);
    if(command)unchanged(frame,mark('send.'+revision).ts);
    scenes.push({revision,...pair(frame),hit:targets[view.hit],count:view.count});
  }
  assert.equal(marks.length,2*requests.length-1+events.length+session.count,'문서 표시 수');

  const tracked=e=>kinds.has(e.args.data?.type);
  const dispatch=named('EventDispatch').filter(tracked);
  assert.equal(dispatch.length,events.length,'전달 구간 수');
  const timing=named('EventTiming');
  const began=timing.filter(e=>e.ph==='b'&&tracked(e));
  // 같은 종류와 대상의 두 손가락은 같은 시각과 Timing ID를 가질 수 있다.
  // 두 건의 존재만 대조하고 각 손가락 번호는 캡처 콜백과 전달 순서로 판정한다.
  const inputs=[];
  let click;
  for(const [i,event] of events.entries()){
    const {revision,type,pointer}=event;
    const request=requests[revision-1];
    const frame=frames[revision-1];
    const send=mark('send.'+revision);
    const entered=mark('event.'+i);
    const d=dispatch[i];
    assert.equal(d.args.data.type,type);
    assert.equal(d.ph,'X');
    assert.ok(send.ts<d.ts&&d.ts<=entered.ts&&entered.ts<=d.ts+positive(d.dur));
    assert.ok(d.ts+d.dur<frames[revision].begin);
    const node=request.targets[event.tag==='span'?'span':'B'];
    const extra=intervening(frame,entered.ts);
    const status=reason(frame,extra);
    const item={revision,type,pointer,node,status,timing:type!=='pointermove'};
    if(status==='intervening')item.extra=extra;
    inputs.push(item);
    // Chrome은 이 이동에서 EventTiming을 기록하지 않았다.
    if(type==='pointermove')continue;
    const index=began.findIndex(e=>e.args.data.type===type&&e.ts>=send.ts&&e.ts<=d.ts);
    assert.ok(index>=0,'입력 시간 기록 누락');
    const [entry]=began.splice(index,1);
    assert.equal(entry.args.data.frame,frameId,'다른 페이지의 입력');
    assert.equal(entry.args.data.nodeId,node,'브라우저가 선택한 노드');
    if(type!=='click')continue;
    one(timing.filter(e=>e.ph==='b'&&e.id===entry.id),'클릭 입력 ID 중복');
    const done=one(timing.filter(e=>e.ph==='e'&&e.id===entry.id),'클릭 종료');
    const next=presented(entered);
    assert.equal(done.ts,next.at,'클릭 종료와 프레임 표시');
    assert.ok(frame.sequence<next.started&&next.sequence<frames[revision].started);
    assert.ok(d.ts+d.dur<=next.end&&next.at<frames[revision].begin);
    if(session.count){
      const mutation=mark('count.1');
      assert.ok(entered.ts<mutation.ts&&mutation.ts<=next.end,'카운터 변경과 렌더 구간');
    }
    click={...pair(next),node,after:event.after,changed:Boolean(session.count)};
  }
  assert.equal(began.length,0,'여분의 입력 시간 기록');
  return {test,source,scenes,inputs,...(click?{click}:{})};
}
