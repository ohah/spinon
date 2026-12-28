import {useState} from 'react';

// React가 소유한 노드를 직접 고치지 않는다. 동기 조회는 별도의 분리 트리에서 확인한다.
function measure(n,marks){
  const root=document.createElement('p');
  const node=document.createTextNode('초기');
  root.appendChild(node);
  const mobile=typeof globalThis.spinon!=='undefined';
  const observer=mobile?null:new MutationObserver(()=>{});
  observer?.observe(root,{subtree:true,characterData:true,childList:true});
  let total=0;
  function revision(){
    if(observer){
      total+=observer.takeRecords().length;
      return String(total);
    }
    const key=globalThis.spinon.__internal.commitDocumentBatch([]);
    if(key.changed)throw Error('빈 묶음');
    return key.documentRevision+'/'+key.renderTreeRevision;
  }
  try{
    const before=revision();
    const value='값 '+n;
    node.data=value;
    if(root.textContent!==value)throw Error('읽기');
    marks.push('R');
    const after=revision();
    let name;
    try{root.appendChild(root);}catch(error){name=error.name;}
    const rejected=revision();
    if(name!=='HierarchyRequestError'||before===after||after!==rejected||root.textContent!==value||
        root.firstChild!==node||node.parentNode!==root||root.parentNode!==null)throw Error('거부');
    marks.push('X');
    return [before,after,rejected].join(' ');
  }finally{observer?.disconnect();}
}

export default function App(){
  const [state,set]=useState({n:0,order:'대기',numbers:'없음'});
  const [failed,fail]=useState(false);
  const [height,resize]=useState(8);
  function run(){
    if(state.n===2){resize(24);return;}
    const marks=['S'];
    const n=state.n+1;
    try{
      const numbers=measure(n,marks);
      const canceled=()=>fail(true);
      clearTimeout(setTimeout(canceled,0));
      cancelAnimationFrame(requestAnimationFrame(canceled));
      queueMicrotask(()=>marks.push('M'));
      requestAnimationFrame(()=>{
        marks.push('F');
        set({n,numbers,order:marks.join('')});
      });
      marks.push('E');
    }catch(error){set({n,numbers:'오류',order:String(error.message).slice(0,32)});}
  }
  return <div className="page">
    <p>순서 검사</p>
    <p>{'결과 '+state.n+' '+state.order}</p>
    <p>{'번호 '+state.numbers}</p>
    <p>{failed?'취소 실패':'취소 유지'}</p>
    <div style={{height}}></div>
    <button onClick={run}>실행</button>
  </div>;
}
