const items=Array.from({length:2000},(_,i)=>'Item '+(i+1)+((i+1)%10===0?' red':' blue'));

export function advance(previous) {
  const page=(previous+1)%5;
  if(page===3){
    return {page,title:'Notes',rows:Array.from({length:8},(_,n)=>
      'Chapter '+(n+1)+' opens with a small step.')};
  }
  const rows=page===2||page===4?items.filter(value=>value.includes('red')):items;
  const start=page===1?8:0;
  let title=page===0?'Browse '+rows.length:page===1?'Page 2':'Red '+rows.length;
  if(page===4){
    let result=7;
    for(let i=0;i<2000000;i++)result=(result*17+31)%1000003;
    title='Score '+result;
  }
  return {page,title,rows:rows.slice(start,start+8)};
}
