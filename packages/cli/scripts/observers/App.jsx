import {useEffect,useState,useRef} from 'react';

export default function App(){
  const [step,next]=useState(0);
  const [label,show]=useState('준비 중');
  const state=useRef();
  useEffect(()=>{
    const target=document.getElementById('sample');
    const s=state.current={step:0,trace:'',r:0,i:0};
    const note=value=>{
      s.trace+=value;
      show(s.step+' '+(s.trace||'-')+' '+s.r+'/'+s.i);
    };
    try {
      s.resize=new ResizeObserver(function(entries,observer){
        const [entry]=entries;
        const rect=entry.contentRect;
        const [content]=entry.contentBoxSize;
        const [border]=entry.borderBoxSize;
        s.r++;
        const ok=this===s.resize&&observer===this&&entries.length===1&&entry.target===target&&
          entry instanceof ResizeObserverEntry&&rect instanceof DOMRectReadOnly&&
          rect.x===4&&rect.y===4&&rect.height>0&&content.inlineSize===rect.width&&
          content.blockSize===rect.height&&border.inlineSize===(s.step===1?96:128)&&border.blockSize===48;
        const flags=[this===s.resize,observer===this,entries.length===1,entry.target===target,
          entry instanceof ResizeObserverEntry,rect instanceof DOMRectReadOnly].map(Number);
        note(ok?'R'+rect.width.toFixed(5)+'x'+rect.height.toFixed(5):'크기 오류 '+flags.join('')+' '+[rect.x,rect.y,rect.width,rect.height,
          content.inlineSize,content.blockSize,border.inlineSize,border.blockSize].join(','));
      });
      s.io=new IntersectionObserver(function(entries,observer){
        const [entry]=entries;
        const visible=entry.intersectionRect;
        const box=entry.boundingClientRect;
        s.i++;
        const ok=this===s.io&&observer===this&&entries.length===1&&entry.target===target&&
          entry instanceof IntersectionObserverEntry&&entry.rootBounds.width>=300&&
          entry.time>=0&&box.height===48&&entry.isIntersecting===(visible.width>0)&&
          this.thresholds.join(',')==='0,0.75'&&this.takeRecords().length===0&&
          entry.intersectionRatio===visible.width/box.width;
        note(ok?'I'+entry.intersectionRatio*100:'교차 오류');
      },{threshold:[0.75,0]});
      s.start=()=>{
        for(let i=0;i<2;i++){
          s.resize.observe(target);
          s.io.observe(target);
        }
      };
      s.advance=()=>{
        s.step++;
        s.trace='';
        if(s.step===4){
          s.resize.unobserve(target);
          s.io.disconnect();
          setTimeout(()=>note(''),300);
        }
        if(s.step===5) s.start();
        next(s.step);
      };
      requestAnimationFrame(()=>note('F'));
      s.start();
    } catch(e) {show('오류 '+e.name);}
    return ()=>{s.resize?.disconnect();s.io?.disconnect();};
  },[]);
  return <div>
    <div id="sample" className={['wide','half','out','in','wide','wide'][step]}></div>
    <p>관찰 확인</p><p>{label}</p>
    <button onClick={()=>state.current.advance()}>다음</button>
  </div>;
}
