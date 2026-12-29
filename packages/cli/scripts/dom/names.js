async function compareDom(change){
  const checks=[];
  const row=(name,...values)=>checks.push([name,...values]);
  const err=fn=>{try{fn();return '성공';}catch(e){return e.name;}};
  const search=Document.prototype.getElementsByName;
  const find=value=>search.call(document,value);
  const ids=list=>Array.from(list,n=>n.id);
  const live=find('first'),empty=find(''),other=find('second');
  const a=document.getElementById('a'),b=document.getElementById('b');
  const last=document.getElementById('last');
  const saved=document.querySelectorAll('[name="first"]');
  row('형식',search.name,search.length,typeof a.getElementsByName,
    live instanceof NodeList,live instanceof HTMLCollection,Object.prototype.toString.call(live));
  row('공유',find('first')===live,empty===other,live===document.childNodes,live===saved,
    live===document.getElementsByClassName('first'),live===document.getElementsByTagName('first'));
  row('일치',ids(live),ids(find('First')),ids(other),ids(saved));
  row('여백',ids(find(' 한 글 ')),ids(find('한 글')),ids(find('First ')),ids(find('*')));
  row('빈 값',ids(empty),ids(find('missing')),ids(find('item')),ids(find('ITEM')));
  row('번호',live.item('1')===live[1],live.item(4294967296)===a,live.item(-1),
    live.length,live[2]===last,live[3]===undefined);
  row('이름 접근',typeof live.namedItem,live.a===undefined,typeof find('item').item,'last' in live);
  row('열거',Object.keys(live),Array.from(live.keys()),Array.from(live.entries(),([i,n])=>[i,n.id]));
  const seen=[];
  live.forEach((node,i,list)=>seen.push([node.id,i,list===live]));
  row('반복',seen,ids(live.values()));
  row('잘못된 인수',err(()=>search.call(document)),err(()=>find(Symbol())),
    err(()=>live.item()),err(()=>live.item(0n)),err(()=>live.item(Symbol())));
  row('잘못된 수신자',err(()=>search.call(a,'first')),err(()=>search.call({},'first')),
    err(()=>NodeList.prototype.item.call(a,0)),err(()=>HTMLCollection.prototype.item.call(live,0)));
  let calls=0;
  const convert={toString(){calls++;return 'first';}};
  row('문자 변환',err(()=>search.call(null,convert)),calls,find(convert)===live,calls,
    err(()=>find({toString(){throw new RangeError();}})),ids(find(null)),ids(find(undefined)));
  const detached=document.createElement('input');
  detached.setAttribute('name','first');
  row('분리한 요소',ids(live),detached.isConnected,live[0]===a);
  for(const [stage,next] of [['변경',true],['복원',false]]){
    change(next);
    for(let i=0;i<40&&a.getAttribute('name')!==(next?'second':'first');i++){
      await new Promise(done=>setTimeout(done,16));
    }
    row(stage+' 속성',a.getAttribute('name'),b.getAttribute('name'),
      document.getElementById('c').hasAttribute('name'),last.getAttribute('name'));
    row(stage+' 목록',ids(live),ids(empty),ids(other),ids(find('First')));
    row(stage+' 동일성',find('first')===live,find('')===empty,find('second')===other,
      document.getElementById('a')===a,live[0]===(next?b:a));
    row(stage+' 순서',ids(saved),ids(document.querySelectorAll('[name="first"]')),Object.keys(live));
  }
  return {checks};
}
