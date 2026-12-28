import {useRef,useState} from 'react';
import {createPngCache} from '@spinon/platform/png';

const cache=createPngCache('ORIGIN');
const stages=['준비','처음','재사용','교체','오류 복구','다시 받기'];

export default function App(){
  const [stage,step]=useState(0);
  const [src,show]=useState(null);
  const [busy,loading]=useState(false);
  const [failure,fail]=useState('');
  const generation=useRef(0);
  async function select(path){
    const current=++generation.current;
    const value=await cache.load(path);
    if(generation.current===current)show(value);
    return value;
  }
  async function next(){
    loading(true);
    try{
      if(stage===0){
        const cancel=new AbortController();
        const first=cache.load('/a.png',{signal:cancel.signal}).then(()=>false,e=>e===42);
        const second=select('/a.png');
        const third=cache.load('/a.png');
        cancel.abort(42);
        if(!await first||await second!==await third)throw Error('동시 요청');
      }else if(stage===1){
        const cached=await select('/a.png');
        if(cached!==src)throw Error('재사용');
      }else if(stage===2){
        const [late,selected]=await Promise.all([select('/slow.png'),select('/b.png')]);
        if(late!==src||late===selected)throw Error('교체');
      }else if(stage===3){
        for(const path of ['/broken.png','/filter.png','/short.png','/long.png','/missing.png','/redirect.png','/oversized.png']){
          try{await select(path);}catch(e){if(e instanceof TypeError)continue;throw e;}
          throw Error('오류 허용');
        }
      }else{
        cache.clear();
        await select('/a.png');
      }
      step(stage+1);
    }catch(error){
      fail('실패 '+stage+' '+error.name);
    }finally{loading(false);}
  }
  return <div>
    <p>원격 그림</p>
    <p>{failure||stages[stage]}</p>
    <div className="box">{src&&<img src={src} alt="표지"/>}</div>
    <button onClick={next} disabled={busy||!!failure||stage===5}>다음</button>
  </div>;
}
