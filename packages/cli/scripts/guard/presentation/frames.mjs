// 한 문서의 렌더링 구간과 그리기, Chrome 표시 신호를 대조한다.
// 순번이 0인 피드백이나 가까운 시각의 다른 그리기로 결손을 채우지 않는다.
import assert from 'node:assert/strict';

export function one(rows,reason){
  assert.equal(rows.length,1,reason);
  return rows[0];
}
export function positive(n){
  assert.ok(Number.isSafeInteger(n)&&n>0);
  return n;
}
const sameThread=(e,m)=>e.pid===m.pid&&e.tid===m.tid;
export function timeline({dataLossOccurred,loaderId,trace}){
  assert.equal(dataLossOccurred,false);
  assert.match(loaderId,/^[0-9A-F]{32}$/);
  const ordered=trace.toSorted((a,b)=>a.ts-b.ts);
  const named=name=>ordered.filter(e=>e.name===name);
  const marks=ordered.filter(e=>e.name.startsWith('spinon.'));
  const first=one(named('spinon.scene.1'),'시작 장면');
  const drawings=named('DrawFrame');
  const drawing=drawings[0];
  assert.ok(drawing);
  positive(drawing.args.layerTreeId);
  positive(first.pid);
  positive(first.tid);
  positive(drawing.tid);
  for(const e of ordered){
    positive(e.ts);
    if(e.name==='DrawFrame'){
      assert.equal(e.cat,'disabled-by-default-devtools.timeline.frame');
      assert.equal(e.pid,first.pid);
      assert.ok(sameThread(e,drawing));
      assert.equal(e.args.layerTreeId,drawing.args.layerTreeId);
      assert.equal(e.ph,'I');
      positive(e.args.frameSeqId);
    }else{
      assert.ok(sameThread(e,first),'다른 프로세스 또는 스레드');
      if(e.name.startsWith('spinon.')){
        assert.equal(e.ph,'I');
        assert.equal(e.cat,'blink.user_timing');
        assert.equal(e.args.data.navigationId,loaderId,'다른 문서');
      }else assert.equal(e.cat,'devtools.timeline');
    }
  }
  const mark=key=>one(named('spinon.'+key),'표시 중복 또는 누락 '+key);
  const frames=named('AnimationFrame');
  const starts=frames.filter(e=>e.ph==='b');
  const signals=named('AnimationFrame::Presentation');
  const intervals=[];
  let open;
  for(const e of frames){
    if(e.ph==='b'){
      assert.ok(!open,'중첩된 렌더 구간');
      open=e;
    }else if(e.ph==='e'){
      assert.ok(open,'렌더 시작 누락');
      assert.deepEqual(e.id2,open.id2);
      intervals.push([open,e]);
      open=undefined;
    }
  }
  assert.ok(!open,'렌더 종료 누락');
  const source=one(intervals.filter(([b,e])=>b.ts<=first.ts&&first.ts<=e.ts),
    '첫 장면의 렌더 구간')[0].args.animation_frame_timing_info.begin_frame_id.source_id;
  positive(source);

  function presented(marker){
    const [b,e]=one(intervals.filter(([b,e])=>b.ts<=marker.ts&&marker.ts<=e.ts),'렌더 구간');
    const id=b.args.id;
    assert.match(id,/^[0-9a-f]{16}$/);
    one(starts.filter(s=>s.args.id===id),'렌더 ID');
    const key=b.args.animation_frame_timing_info.begin_frame_id;
    assert.equal(key.source_id,source,'다른 프레임 출처');
    const started=positive(key.sequence_number);
    const signal=one(signals.filter(s=>s.args.id===id),'표시 신호');
    assert.equal(signal.ph,'n');
    assert.deepEqual(signal.id2,b.id2);
    // 같은 렌더 ID에 시작 순번과 다른 표시 순번이 온 기록도 있다. 별도 판정으로 남긴다.
    assert.equal(signal.args.begin_frame_id.source_id,source,'표시 출처');
    const sequence=positive(signal.args.begin_frame_id.sequence_number);
    assert.ok(sequence>=started,'역행한 표시 순번');
    one(signals.filter(s=>s.args.begin_frame_id.sequence_number===sequence),'표시 순번 중복');
    const begin=one(frames.filter(f=>f.ph==='s'&&f.ts===b.ts),'렌더 흐름 시작');
    assert.ok(Number.isSafeInteger(begin.id)&&begin.id>=0);
    one(frames.filter(f=>f.ph==='s'&&f.id===begin.id),'렌더 흐름 중복');
    const end=one(frames.filter(f=>f.ph==='f'&&f.id===begin.id),'렌더 흐름 종료');
    assert.equal(end.ts,signal.ts);
    const draw=one(drawings.filter(d=>d.args.frameSeqId===sequence),'같은 순번의 그리기');
    assert.ok(e.ts<=draw.ts&&draw.ts<=signal.ts,'렌더와 그리기 및 표시 순서');
    return {started,sequence,id,at:signal.ts,begin:b.ts,end:e.ts,draw:draw.ts};
  }

  // 전송 당시와 처리기 진입 시점 양쪽에서 다른 그리기가 끼어들지 않아야 한다.
  function intervening(frame,until){
    assert.ok(frame.at<until,'표시 전에 입력');
    const extra=drawings.filter(d=>frame.draw<d.ts&&d.ts<=until);
    const changes=signals.filter(s=>s.args.begin_frame_id.sequence_number>0&&frame.at<s.ts&&s.ts<=until);
    return {draws:extra.map(d=>d.args.frameSeqId),signals:changes.map(s=>s.args.begin_frame_id.sequence_number)};
  }
  function unchanged(frame,until){
    const {draws,signals}=intervening(frame,until);
    assert.ok(!draws.length&&!signals.length,'중간에 추가 그리기');
  }
  return {source,marks,mark,named,presented,unchanged,intervening};
}
