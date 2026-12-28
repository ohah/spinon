import {useState} from 'react';
import {advance} from './workload';
import icon from './icon.png';

export default function Counter(){
  const [state,show]=useState(()=>advance(-1));
  return <div>
    <p className="title">{state.title}</p>
    <button onClick={()=>show(advance(state.page))}>Next</button>
    <img alt="" src={icon}/>
    {state.rows.map(value=><p key={value}>{value}</p>)}
  </div>;
}
