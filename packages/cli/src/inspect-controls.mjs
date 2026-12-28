// 컨트롤 순서는 호스트에 넘긴 배열 순서다. 화면 낭독기의 탐색 순서는 추정하지 않는다.
const roles=new Map([
  ['button','button'],['input','textbox'],['p','staticText'],['a','link'],
  ['img','image'],['ul','list'],['li','listitem'],
]);

export function applyControls(nodes,rows){
  if(!Array.isArray(nodes)||!Array.isArray(rows)||rows.length>nodes.length)return false;
  const entries=new Map(nodes.map((node,index)=>[node.node,{node,index}]));
  const controls=new Map();
  let previous=-1,heading=false,back=false,list=0,empty=false;
  for(const row of rows){
    if(!Array.isArray(row)||row.length!==2)return false;
    const [id,flags]=row;
    const target=entries.get(id);
    if(!target||target.index<=previous||!Number.isInteger(flags)||flags<0||flags>15)return false;
    previous=target.index;
    const {tag,parent,disabled}=target.node;
    const role=roles.get(tag);
    if(!role)return false;
    if(tag==='li'){
      if(!list||parent!==list)return false;
      empty=false;
    }else{
      if(empty)return false;
      list=tag==='ul'?id:0;
      empty=!!list;
    }
    const hasName=!!(flags&1),screenTitle=!!(flags&2),backTarget=!!(flags&4),enabled=!!(flags&8);
    if((tag==='li'||tag==='ul')?!enabled:enabled===disabled)return false;
    if(tag==='li'&&!hasName)return false;
    if(screenTitle&&(heading||tag!=='p'||!hasName))return false;
    if(backTarget&&(back||tag!=='button'||!enabled))return false;
    heading||=screenTitle;
    back||=backTarget;
    controls.set(id,{role,order:controls.size,hasName,enabled,screenTitle,backTarget});
  }
  if(empty)return false;
  // 모두 맞는 경우에만 조사 응답에 넣어 과거 형식과 컨트롤 부재를 구분한다.
  for(const node of nodes)node.accessibility=controls.get(node.node)??null;
  return true;
}
