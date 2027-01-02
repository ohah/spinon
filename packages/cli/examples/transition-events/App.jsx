import {useEffect,useRef,useState} from 'react';

const letters={transitionrun:'r',transitionstart:'s',transitionend:'e',transitioncancel:'c'};
const wait=ms=>new Promise(done=>setTimeout(done,ms));

/** 전환마다 받은 이벤트를 순서대로 적는다. 함께 시작한 전환끼리의 순서는 브라우저가 정하지 않는다. */
function summarize(events) {
  const rows=new Map();
  for(const e of events){
    const key=e.target.id+e.pseudoElement+' '+e.propertyName;
    const end=e.type==='transitionend'?e.elapsedTime:'';
    rows.set(key,(rows.get(key)??'')+letters[e.type]+end);
  }
  const ends=events.filter(e=>e.type==='transitionend').map(e=>e.propertyName);
  return [...[...rows].sort().map(row=>row.join(' ')),'끝 '+(ends.join('>')||'없음')].join(', ');
}

export default function App() {
  const [classes,paint]=useState({});
  const [hidden,hide]=useState({});
  const [lines,report]=useState(['대기']);
  const seen=useRef([]), calls=useRef({react:0,handler:0});

  useEffect(()=>{
    const stop=new AbortController();
    const record=e=>{ if(!seen.current.includes(e))seen.current.push(e); };
    // 지운 요소의 이벤트는 문서까지 올라오지 않으므로 요소에서도 듣는다.
    for(const target of [document,document.getElementById('gone')]){
      for(const type of Object.keys(letters))target.addEventListener(type,record,{signal:stop.signal});
    }
    document.getElementById('back').ontransitionend=()=>{calls.current.handler++;};
    return ()=>stop.abort();
  },[]);

  // 닫히는 모습을 모두 보여준 뒤에 알림을 지운다.
  function close(event) {
    calls.current.react++;
    if(event.propertyName==='transform')hide(v=>({...v,toast:true}));
  }

  async function run() {
    const results=[];
    const take=name=>results.push(name+' '+summarize(seen.current.splice(0)));
    paint({toast:'closing'});
    await wait(900);
    take('닫기');
    results.push('알림 '+(document.getElementById('toast')?'남음':'지움'));
    paint(v=>({...v,back:'on'}));
    await wait(120);
    paint(v=>({...v,back:''}));
    await wait(900);
    take('되돌리기');
    const gone=document.getElementById('gone');
    paint(v=>({...v,gone:'on'}));
    await wait(300);
    hide(v=>({...v,gone:true}));
    await wait(300);
    const last=seen.current.at(-1);
    take('지우기');
    results.push('분리 '+(last?.target===gone&&!gone.isConnected));
    paint(v=>({...v,mark:'on'}));
    await wait(700);
    const ok=seen.current.every(e=>e instanceof TransitionEvent&&e.isTrusted&&e.bubbles&&e.cancelable);
    take('지연');
    results.push(['호출 React',calls.current.react,'처리기',calls.current.handler,ok?'정상':'다름'].join(' '));
    report(results);
  }

  const item=(name,props)=>hidden[name]?null:
    <div id={name} className={'item '+name+' '+(classes[name]??'')} {...props}/>;
  return <div>
    <button onClick={run}>이벤트 기록하기</button>
    <div className="log">{lines.map(line=><p key={line}>{line}</p>)}</div>
    {item('toast',{onTransitionEnd:close})}
    {item('back')}
    {item('gone')}
    {item('mark')}
    <div className="tail"/>
  </div>;
}
