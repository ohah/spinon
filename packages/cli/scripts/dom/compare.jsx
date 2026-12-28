import {useState} from 'react';

// CHECKS
const expected=/* ORACLE */[];
export default function App(){
  const [label,show]=useState('대기');
  const [runs,setRuns]=useState(0);
  function start(){
    const fail=e=>show('실패 '+e.name+' '+e.message.slice(0,90));
    try {
      const result=compareDom();
      setTimeout(()=>{
        try {
          result.later();
          if(expected.length!==result.checks.length) throw Error('행 수');
          for(let i=0;i<expected.length;i++){
            if(JSON.stringify(result.checks[i])!==JSON.stringify(expected[i])) {
              throw Error(i+' '+JSON.stringify(result.checks[i]));
            }
          }
          show('일치 '+expected.length+' · '+(runs+1)+'회');
          setRuns(runs+1);
        } catch(error){fail(error);}
      },20);
    } catch(error){fail(error);}
  }
  return <div className="page">
    <p className="title">문서 확인</p>
    <p>{label}</p>
    <button onClick={start}>검사</button>
  </div>;
}
