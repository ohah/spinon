async function compareDom(change) {
  const box=document.getElementById('box');
  const other=document.getElementById('empty');
  const scenarios=[
    ['유지',()=>{}],
    ['첫째 해제',o=>o.unobserve(box)],
    ['둘째 해제',o=>o.unobserve(other)],
    ['모두 해제',o=>o.disconnect()],
    ['다시 등록',o=>{o.unobserve(box);o.observe(box);}],
    ['종류 변경',o=>o.observe(box,{box:'border-box'})],
    ['같은 종류',o=>o.observe(box)],
    ['해제 후 등록',o=>{o.disconnect();o.observe(box);}],
  ];
  const checks=[];
  const groups=scenarios.map(([label,modify])=>{
    const calls=[];
    const early=new ResizeObserver(()=>{
      early.disconnect();
      calls.push('앞');
      modify(late);
    });
    const late=new ResizeObserver(function(entries,owner){
      calls.push([this===late,owner===late,...entries.map(e=>[e.target.id,e.contentRect.width])]);
    });
    late.observe(box);
    late.observe(other);
    early.observe(box);
    return {early,late,label,calls};
  });
  // 마지막 관찰자에게 해당 너비가 전달되어야 이 단계가 끝난다.
  const sample=async(label,width)=>{
    await new Promise((resolve,reject)=>{
      const last=new ResizeObserver(([entry])=>{
        if(entry.contentRect.width!==width)return;
        last.disconnect();
        clearTimeout(timeout);
        resolve();
      });
      const timeout=setTimeout(()=>{last.disconnect();reject(Error('크기 묶음 대기'));},4000);
      last.observe(box);
    });
    for(const group of groups)checks.push([label+' '+group.label,group.calls.splice(0)]);
  };
  try{
    await sample('첫 묶음',72);
    await sample('다음 묶음',72);
    change(true);
    await sample('너비 변경',88);
    change(false);
    await sample('복원',72);
    return {checks};
  }finally{
    for(const group of groups){group.early.disconnect();group.late.disconnect();}
  }
}
