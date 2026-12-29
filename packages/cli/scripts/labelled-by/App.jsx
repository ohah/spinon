import {useState} from 'react';
import image from './image.png';

export default function App(){
  const [step,next]=useState(0);
  const [hits,press]=useState(0);
  const [links,open]=useState(0);
  const ref=(first,second)=>[first,second,'left missing',undefined,first][step];
  return <div className="page">
    <p>{'단계 '+step+' 버튼 '+hits+' 링크 '+links}</p>
    <button id="action" aria-label="확인" aria-labelledby={ref('action left','left action')}
      onClick={()=>press(n=>n+1)}>진행</button>
    <a href="#help" aria-label="안내" aria-labelledby={ref('right missing left','left\tright')}
      onClick={()=>open(n=>n+1)}>자세히</a>
    <img src={image} alt="도형" aria-labelledby={ref('right right','left')}/>
    <input type="text" placeholder="검색" aria-labelledby={ref('note','right')}/>
    <ul aria-label="목록" aria-labelledby={ref('left','right')}>
      <li aria-label="항목" aria-labelledby={ref('right','note')}>한 줄</li>
    </ul>
    <button onClick={()=>next(n=>Math.min(4,n+1))}>다음</button>
    <div className="notes">
      {step!==2&&<span id="left">{step===1?'신청':'예약'}</span>}
      <span id="right">내역</span>
      <span id="note" aria-labelledby="right">  이름   찾기  </span>
      {step!==2&&<span id="left">나중</span>}
    </div>
  </div>;
}
