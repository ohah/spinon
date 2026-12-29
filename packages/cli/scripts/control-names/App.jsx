import {useState} from 'react';
import image from './image.png';

export default function App(){
  const [step,next]=useState(0);
  const [taps,hit]=useState(0);
  const name=text=>['','   ',text,undefined][step];
  return <div className="page">
    <p>{'단계 '+step+' 호출 '+taps}</p>
    <a href="#help" aria-label={name('상세 안내')} onClick={()=>hit(n=>n+1)}>안내 보기</a>
    <img src={image} alt="파란 그림" aria-label={name('작품')} />
    <img src={image} alt="" aria-label="" />
    <input type="text" placeholder="제목 검색" aria-label={name('검색어')} />
    <button onClick={()=>next(n=>Math.min(3,n+1))}>다음</button>
  </div>;
}
