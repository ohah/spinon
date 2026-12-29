import {useState} from 'react';

// CHECKS
const expected=/* ORACLE */[];
export default function App(){
  const [runs,setRuns]=useState(0);
  const [error,fail]=useState('');
  const label=runs%2?'다시 검사':'확인 시작';
  function start(){
    try {
      const button=document.querySelector('button');
      if(button.ariaLabel!==label) throw Error('연결된 버튼의 이름');
      const result=compareDom();
      setTimeout(()=>{
        try {
          result.later();
          if(result.checks.length!==expected.length) throw Error('행 수');
          for(let i=0;i<expected.length;i++){
            if(JSON.stringify(result.checks[i])!==JSON.stringify(expected[i])){
              throw Error(i+' '+JSON.stringify(result.checks[i]));
            }
          }
          setRuns(runs+1);
        } catch(e){fail('실패 '+e.message.slice(0,90));}
      },20);
    } catch(e){fail('실패 '+e.message.slice(0,90));}
  }
  return <div className="page">
    <p className="title">문서 확인</p>
    <p>{error||(runs?'일치 '+expected.length+' · '+runs+'회':'대기')}</p>
    <button aria-label={label} onClick={start}>검사</button>
  </div>;
}
