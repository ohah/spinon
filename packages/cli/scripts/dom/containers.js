async function compareDom(change) {
  const checks=[];
  const names=['box','inner','one','two','three','four'];
  const nodes=names.map(name=>document.getElementById(name));
  const styles=nodes.map(node=>getComputedStyle(node));
  for(const [step,next] of [['처음',false],['변경',true],['복원',false]]){
    if(step!=='처음')change(next);
    let rows;
    for(let n=0;n<80;n++){
      await new Promise(done=>setTimeout(done,24));
      if(nodes[0].className!==(next?'next':'start'))continue;
      try {
        rows=nodes.map((node,i)=>{
          const {left,top,width,height}=node.getBoundingClientRect();
          const style=styles[i];
          return [step+' '+names[i],left,top,width,height,style.width,style.height,style.backgroundColor];
        });
        break;
      } catch(e) {if(e.name!=='InvalidStateError')throw e;}
    }
    if(!rows)throw Error(step+' 제출 대기');
    checks.push(...rows);
  }
  return {checks};
}
