import {useState} from 'react';

// CHECKS
const expected=/* ORACLE */[];
function equal(a,b){
  if(Array.isArray(a)) return Array.isArray(b)&&a.length===b.length&&a.every((v,i)=>equal(v,b[i]));
  if(typeof a==='number') return typeof b==='number'&&Math.abs(a-b)<=0.00001;
  return a===b;
}
export default function App(){
  const [label,show]=useState('대기');
  const [runs,setRuns]=useState(0);
  const [next,change]=useState(false);
  async function start(){
    try {
      const result=await compareDom(change);
      if(expected.length!==result.checks.length) throw Error('행 수');
      for(let i=0;i<expected.length;i++){
        if(!equal(result.checks[i],expected[i])) {
          throw Error(i+' '+JSON.stringify(result.checks[i]));
        }
      }
      show('일치 '+expected.length+' · '+(runs+1)+'회');
      setRuns(runs+1);
    } catch(e) {show('실패 '+e.name+' '+e.message.slice(0,105));}
  }
  return <div className="page">
    <div id="box" className="start" style={{height:next?68:44}}></div>
    <div id="hidden"></div><div id="empty"></div>
    <p>문서 확인</p><p>{label}</p>
    <button onClick={start}>검사</button>
  </div>;
}
