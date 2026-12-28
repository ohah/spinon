// SC-UI-001은 빈 문서와 앱이 소유하지 않는 분리 트리에서 같은 연산을 사용한다.
function compareDom(doc=document, attached=false){
  const checks=[], revisions=[];
  const mobile=typeof globalThis.spinon!=='undefined';
  const monitor=attached&&!mobile?new MutationObserver(()=>{}):null;
  if(attached&&doc.childNodes.length) throw Error('빈 문서가 아님');
  if(monitor) monitor.observe(doc,{subtree:true,childList:true,attributes:true,characterData:true});
  let count=0;
  const record=label=>{
    if(mobile){
      const result=globalThis.spinon.__internal.commitDocumentBatch([]);
      if(result.changed) throw Error('빈 묶음이 문서를 변경함');
      revisions.push([label,String(result.documentRevision),String(result.renderTreeRevision)]);
    } else if(monitor){
      count+=monitor.takeRecords().length;
      revisions.push([label,count]);
    }
  };
  record('empty');
  const root=doc.createElement('div');
  root.setAttribute('id','root');
  const left=doc.createTextNode('left');
  const span=doc.createElement('span');
  const middle=doc.createTextNode('middle');
  const right=doc.createTextNode('right');
  const em=doc.createElement('em');
  const end=doc.createTextNode('end');
  const children=root.childNodes;
  const expected=[];
  const read=node=>{
    const list=Array.from(node.childNodes);
    for(const [i,item] of list.entries()){
      if(item.parentNode!==node||item.previousSibling!==(list[i-1]??null)||
          item.nextSibling!==(list[i+1]??null)||node.childNodes.item(i)!==item) throw Error('노드 관계');
    }
    return [node.nodeType,node.nodeName,node.textContent,list.map(read)];
  };
  const capture=(label,error=null)=>{
    if(root.parentNode!==(attached?doc:null)||children.length!==expected.length||
        children!==root.childNodes||root.getAttribute('id')!=='root'||
        expected.some((item,index)=>children[index]!==item)) throw Error('루트 '+label);
    if(attached&&(doc.documentElement!==root||doc.getElementById('root')!==root)) throw Error('문서 '+label);
    checks.push([label,error,read(root)]);
    record(label);
  };
  if(attached) doc.appendChild(root);
  capture('root');
  for(const [name,parent,child] of [
    ['left',root,left],['span',root,span],['middle',span,middle],
    ['right',root,right],['em',root,em],['end',em,end]
  ]){
    if(parent.appendChild(child)!==child) throw Error('삽입 결과');
    if(parent===root) expected.push(child);
    capture(name);
  }
  if(root.textContent!=='leftmiddlerightend') throw Error('문자열 순서');
  const before=JSON.stringify(checks.at(-1)[2]);
  for(const [name,parent] of [['self',root],['descendant',span]]){
    let error;
    try{parent.appendChild(root);}catch(e){error=e.name;}
    if(error!=='HierarchyRequestError') throw Error('예외 '+name+' '+error);
    capture(name,error);
    if(JSON.stringify(checks.at(-1)[2])!==before) throw Error('거부 전 트리');
    if(mobile||monitor){
      const current=revisions.at(-1).slice(1);
      if(String(current)!==String(revisions.at(-2).slice(1))) throw Error('거부 전 변경 번호');
    }
  }
  root.removeChild(em);
  expected.pop();
  if(em.parentNode!==null) throw Error('연결 해제');
  capture('remove');
  root.appendChild(em);
  expected.push(em);
  capture('restore');
  if(JSON.stringify(checks.at(-1)[2])!==before) throw Error('복구 트리');
  monitor?.disconnect();
  return {checks,revisions,later(){
    if(children[3]!==em||end.parentNode!==em||JSON.stringify(read(root))!==before) throw Error('연결 보존');
  }};
}

;(()=>{const value=compareDom(document,true);value.later();if(JSON.stringify(value.checks)!=="[[\"root\",null,[1,\"DIV\",\"\",[]]],[\"left\",null,[1,\"DIV\",\"left\",[[3,\"#text\",\"left\",[]]]]],[\"span\",null,[1,\"DIV\",\"left\",[[3,\"#text\",\"left\",[]],[1,\"SPAN\",\"\",[]]]]],[\"middle\",null,[1,\"DIV\",\"leftmiddle\",[[3,\"#text\",\"left\",[]],[1,\"SPAN\",\"middle\",[[3,\"#text\",\"middle\",[]]]]]]],[\"right\",null,[1,\"DIV\",\"leftmiddleright\",[[3,\"#text\",\"left\",[]],[1,\"SPAN\",\"middle\",[[3,\"#text\",\"middle\",[]]]],[3,\"#text\",\"right\",[]]]]],[\"em\",null,[1,\"DIV\",\"leftmiddleright\",[[3,\"#text\",\"left\",[]],[1,\"SPAN\",\"middle\",[[3,\"#text\",\"middle\",[]]]],[3,\"#text\",\"right\",[]],[1,\"EM\",\"\",[]]]]],[\"end\",null,[1,\"DIV\",\"leftmiddlerightend\",[[3,\"#text\",\"left\",[]],[1,\"SPAN\",\"middle\",[[3,\"#text\",\"middle\",[]]]],[3,\"#text\",\"right\",[]],[1,\"EM\",\"end\",[[3,\"#text\",\"end\",[]]]]]]],[\"self\",\"HierarchyRequestError\",[1,\"DIV\",\"leftmiddlerightend\",[[3,\"#text\",\"left\",[]],[1,\"SPAN\",\"middle\",[[3,\"#text\",\"middle\",[]]]],[3,\"#text\",\"right\",[]],[1,\"EM\",\"end\",[[3,\"#text\",\"end\",[]]]]]]],[\"descendant\",\"HierarchyRequestError\",[1,\"DIV\",\"leftmiddlerightend\",[[3,\"#text\",\"left\",[]],[1,\"SPAN\",\"middle\",[[3,\"#text\",\"middle\",[]]]],[3,\"#text\",\"right\",[]],[1,\"EM\",\"end\",[[3,\"#text\",\"end\",[]]]]]]],[\"remove\",null,[1,\"DIV\",\"leftmiddleright\",[[3,\"#text\",\"left\",[]],[1,\"SPAN\",\"middle\",[[3,\"#text\",\"middle\",[]]]],[3,\"#text\",\"right\",[]]]]],[\"restore\",null,[1,\"DIV\",\"leftmiddlerightend\",[[3,\"#text\",\"left\",[]],[1,\"SPAN\",\"middle\",[[3,\"#text\",\"middle\",[]]]],[3,\"#text\",\"right\",[]],[1,\"EM\",\"end\",[[3,\"#text\",\"end\",[]]]]]]]]") throw Error("SC-UI-001 tree");if(JSON.stringify(value.revisions)!=="[[\"empty\",\"0\",\"0\"],[\"root\",\"9\",\"1\"],[\"left\",\"10\",\"2\"],[\"span\",\"11\",\"3\"],[\"middle\",\"12\",\"4\"],[\"right\",\"13\",\"5\"],[\"em\",\"14\",\"6\"],[\"end\",\"15\",\"7\"],[\"self\",\"15\",\"7\"],[\"descendant\",\"15\",\"7\"],[\"remove\",\"16\",\"8\"],[\"restore\",\"17\",\"9\"]]") throw Error("SC-UI-001 revision");})();
