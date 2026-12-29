import assert from 'node:assert/strict';
import {positive} from './frames.mjs';

// 수집기가 생성한 요청과 별개로 고정한 입력과 기대 결과다.
const actions={
  tap:['start','end','extraEnd'],
  pan:['start','pan','cancel'],
  cancel:['start','cancel','extraMove','extraEnd'],
  multi:['start','second','end'],
  switch:['start','hideEnd'],
  detached:['copyStart','end'],
};
export const tests=Object.keys(actions);
const rejection='DevTools Input.dispatchTouchEvent: Must send a TouchStart first to start a new touch.';
const point={id:1,x:201,y:150};
const start={type:'touchStart',touchPoints:[point]};
const end={type:'touchEnd',touchPoints:[]};
const move={type:'touchMove',touchPoints:[{id:1,x:201,y:40}]};
const commands={start,copyStart:start,end,hideEnd:end,extraEnd:end,pan:move,extraMove:move,
  second:{type:'touchStart',touchPoints:[point,{id:2,x:231,y:150}]},
  cancel:{type:'touchCancel',touchPoints:[]},result:null};

export function checkTargets(session,mode){
  const {test,initial,requests}=session;
  const copy=test==='detached';
  const change=test==='switch';
  const count=Number(test==='tap'||(change&&mode==='browser'));
  assert.equal(session.count,count,'앱 호출 수');
  const keys=['A','span','B'];
  assert.deepEqual(Object.keys(initial).sort(),[...keys].sort());
  const ids=keys.map(k=>positive(initial[k]));
  assert.equal(new Set(ids).size,3);
  assert.deepEqual(requests.map(r=>r.action),[...actions[test],'result']);
  const current=requests[0].targets;
  if(copy){
    assert.equal(current.B,initial.B);
    assert.equal(new Set([...ids,positive(current.A),positive(current.span)]).size,5,'복사본 노드');
  }else assert.deepEqual(current,initial);
  for(const [i,{action,targets,command,rejection:error,view}] of requests.entries()){
    assert.deepEqual(targets,current,'문서의 노드 교체');
    assert.deepEqual(command,commands[action],'요청 좌표 또는 종류');
    assert.equal(error,action.startsWith('extra')?rejection:null);
    const hidden=change&&i>=1;
    assert.deepEqual(view,{revision:i+1,hit:hidden?'B':'A',original:!copy,count:i>=2?count:0,
      bounds:hidden?[[0,0,0,0],[101,100,200,100]]:[[101,100,200,100],[101,200,200,100]]});
  }

  function event(revision,type,pointer=2){
    const click=type==='click';
    const b=change&&click;
    return {revision,type,trusted:true,kind:'touch',pointer,primary:pointer===2&&!click,
      target:b?'B':'A',tag:b?'button':'span',original:!copy&&!b,
      count:0,after:!b||mode==='browser'};
  }
  const expected=[event(1,'pointerdown')];
  if(test==='multi')expected.push(event(2,'pointerdown',3),event(3,'pointerup'),event(3,'pointerup',3));
  else if(test==='pan')expected.push(event(2,'pointermove'),event(2,'pointercancel'));
  else if(test==='cancel')expected.push(event(2,'pointercancel'));
  else expected.push(event(2,'pointerup'),event(2,'click'));
  assert.deepEqual(session.events,expected,'브라우저의 포인터 또는 클릭 전달');
  return expected;
}
