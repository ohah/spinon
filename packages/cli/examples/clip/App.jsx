import {useEffect,useRef,useState} from 'react';

const offsets=[[0,0],[72,0],[72,64],[112,64],[120,64],[-40,0],[0,64],[0,96],[0,104],[0,32]];
export default function App() {
  const [stage,advance]=useState(0);
  const [resize,size]=useState(0);
  const [result,report]=useState('대기');
  const calls=useRef(0);
  const reset=useRef(null);
  const [x,y]=offsets[stage];
  useEffect(()=>{
    const target=document.getElementById('sample');
    const r=new ResizeObserver(entries=>{
      const box=entries[0].borderBoxSize[0];
      size(n=>box.inlineSize===80&&box.blockSize===64?n+1:-1);
    });
    const io=new IntersectionObserver(entries=>{
      const entry=entries[0], bounds=entry.boundingClientRect, rect=entry.intersectionRect;
      if(entries.length!==1||entry.target!==target||bounds.width!==80||bounds.height!==64){
        report('오류');
        return;
      }
      report([++calls.current,+entry.isIntersecting,entry.intersectionRatio*100,
        bounds.x,bounds.y,rect.x,rect.y,rect.width,rect.height].join(' '));
    },{threshold:[0,0.125,0.375,0.625,0.875]});
    r.observe(target);
    io.observe(target);
    reset.current=()=>{io.unobserve(target);io.observe(target);};
    return ()=>{reset.current=null;io.disconnect();r.disconnect();};
  },[]);
  return <div>
    <button onClick={()=>stage===9?reset.current?.():advance(n=>n+1)}>영역 검사</button>
    <p>{'단계 '+stage+' 크기 '+resize}</p>
    <p>{result}</p>
    <div className="outer">
      <div className="top" />
      <div className="inner">
        <div style={{height:y}}/>
        <div id="sample" style={{'--left':x+'px'}}/>
        <div className="tail"/>
      </div>
    </div>
  </div>;
}
