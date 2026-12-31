// 원문, 보정한 값, 종류 순서와 실패한 묶음이 각자 독립적인지 확인한다.
(()=>{
  const eq=(a,b,label)=>{if(!Object.is(a,b))throw Error(label);};
  function error(name,fn){
    try{fn();}catch(e){eq(e.name,name,'오류 종류');return;}
    throw Error('예외 누락 '+name);
  }
  const create=()=>document.createElement('input');
  const x=create();
  x.type='number';
  x.defaultValue='5';
  const big='0'.repeat(1048575)+'8';
  x.value=big;
  eq(x.valueAsNumber,8,'상한');
  error('QuotaExceededError',()=>{x.value=big+'1';});
  error('QuotaExceededError',()=>x.cloneNode(true));
  eq(x.value,big,'거부 뒤 값');
  eq(x.defaultValue,'5','거부 뒤 속성');
  x.valueAsNumber=NaN;
  x.defaultValue='9';
  eq(x.value,'','직접 대입');
  eq(x.valueAsNumber,NaN,'빈 값');
  for(const type of ['range','date','week','month','time','datetime-local']){
    x.type=type;
    error('NotSupportedError',()=>x.valueAsNumber);
    error('NotSupportedError',()=>{x.valueAsNumber=1;});
    error('TypeError',()=>{x.valueAsNumber=Infinity;});
  }
  for(const initial of ['text','url','number','hidden']){
    for(const first of [true,false]){
      const z=create();
      const raw='1\n2';
      if(first)z.type=initial;
      z.defaultValue=raw;
      z.type=first?'NuMbEr':initial;
      z.type='NuMbEr';
      const expected=initial==='hidden'||(first&&initial==='number')?'':'12';
      for(const remove of [false,true]){
        if(remove)z.removeAttribute('type');
        const a=z.cloneNode(false);
        eq(a.getAttributeNames().join(),z.getAttributeNames().join(),'속성 순서');
        eq(a.getAttribute('type'),z.getAttribute('type'),'종류 원문');
        eq(a.value,expected,'초기값 보정');
        eq(a.defaultValue,raw,'초기값 원문');
        a.defaultValue='4';
        eq(a.value,'4','후속 변경');
      }
    }
  }
  const el=create();
  el.type='number';
  el.defaultValue='-2.3';
  const setter=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'valueAsNumber').set;
  let calls=0;
  error('TypeError',()=>setter.call({}, {valueOf(){calls++;return 1;}}));
  eq(calls,0,'수신자 먼저');
  eq(el.valueAsNumber,-2.3,'원본');
})();
