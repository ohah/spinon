import {useState} from 'react';

export default function App() {
  const [count, set] = useState(0);
  function add(){
    for(let i=0;i<3;i++)set(value=>value+1);
  }
  return <div>
    <p>화면 검사</p>
    <button className={count===3?'active':''} onClick={add}>세 번 더하기</button>
    <p>합계 {count}</p>
    <p>두 배 {count * 2}</p>
    <div className="space" />
    <p>마지막 줄</p>
  </div>;
}
