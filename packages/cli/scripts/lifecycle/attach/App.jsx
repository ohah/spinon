import {useEffect,useState} from 'react';
import {subscribePlatformAction,subscribePickedFile} from '@spinon/platform';

export default function App(){
  const [n,update]=useState(0);
  const [events,append]=useState('');
  useEffect(()=>{
    const file=subscribePickedFile(({status,file})=>append(s=>s+(status==='cancelled'&&file===null?'F':'?')));
    const camera=subscribePlatformAction(({action,status})=>append(s=>s+(action==='camera'&&status==='unavailable'?'C':'?')));
    return ()=>{file();camera();};
  },[]);
  return <div className="page"><button onClick={()=>update(i=>i+1)}>{n+' '+(events||'-')}</button></div>;
}
