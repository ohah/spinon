import {root,useState} from '@lynx-js/react';
import {advance} from './workload';
import icon from './icon';
import './lynx.css';

function Label({value,kind}){
  return <text className={kind} flatten={false} accessibility-element={true}
    accessibility-label={value} accessibility-traits="text">{value}</text>;
}
function Counter(){
  const [state,show]=useState(advance(-1));
  return <view className="page">
    <Label value={state.title} kind="title"/>
    <view className="button" bindtap={()=>show(advance(state.page))} flatten={false}
      accessibility-element={true} accessibility-enable-tap={true} accessibility-label="Next"
      accessibility-traits="button" accessibility-role-description="button">
      <text className="text" accessibility-element={false}>Next</text>
    </view>
    <image className="icon" src={icon} accessibility-element={false}/>
    {state.rows.map(value=><Label value={value} kind="line" key={value}/>)}
  </view>;
}
root.render(<Counter/>);
