import {useState} from 'react';

// 빌드 시 구동할 초기값과 제한을 넣는다.
const examples = /*examples*/ [];
export default function App() {
  const [index,setIndex]=useState(0);
  const [edit,setEdit]=useState({value:examples[0][2],count:0});
  const [name,limit,,locked]=examples[index];
  const next=()=>{
    setEdit({value:examples[index+1][2],count:0});
    setIndex(index+1);
  };
  return <div className="page">
    <p>Length</p>
    <input type="text" aria-label="Code" value={edit.value} maxLength={limit??undefined}
      readOnly={!!locked} placeholder={name+'-'+edit.count}
      onChange={e=>{
        const value=e.target.value;
        setEdit(old=>({value,count:old.count+1}));
      }}/>
    <p>State {index} {edit.count} {edit.value}</p>
    <button disabled={index+1===examples.length} onClick={next}>Next</button>
  </div>;
}
