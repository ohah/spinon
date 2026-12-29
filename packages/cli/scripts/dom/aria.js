function compareDom() {
  const checks=[];
  const row=(name,...values)=>checks.push([name,...values]);
  const err=fn=>{try{fn();return '성공';}catch(e){return e.name;}};
  const el=document.createElement('button');
  const names=[
    'role','ariaAtomic','ariaAutoComplete','ariaBusy','ariaBrailleLabel','ariaBrailleRoleDescription',
    'ariaChecked','ariaColCount','ariaColIndex','ariaColSpan','ariaCurrent','ariaDescription',
    'ariaDisabled','ariaExpanded','ariaHasPopup','ariaHidden','ariaInvalid','ariaKeyShortcuts',
    'ariaLabel','ariaLevel','ariaLive','ariaModal','ariaMultiLine','ariaMultiSelectable',
    'ariaOrientation','ariaPlaceholder','ariaPosInSet','ariaPressed','ariaReadOnly','ariaRelevant',
    'ariaRequired','ariaRoleDescription','ariaRowCount','ariaRowIndex','ariaRowSpan','ariaSelected',
    'ariaSetSize','ariaSort','ariaValueMax','ariaValueMin','ariaValueNow','ariaValueText',
    'ariaColIndexText','ariaRowIndexText',
  ];
  const proto=Element.prototype;
  const descriptor=name=>Object.getOwnPropertyDescriptor(proto,name);
  for(const name of names){
    const d=descriptor(name);
    const key=name==='role'?'role':'aria-'+name.slice(4).toLowerCase();
    const values=[el[name],d.get.name,d.set.name,d.get.length,d.set.length,d.enumerable,d.configurable];
    el[name]='';
    values.push(el.getAttribute(key),el[name],Object.hasOwn(el,name));
    el.setAttribute(key,' 내용 ');
    values.push(el[name]);
    el[name]=false;
    values.push(el.getAttribute(key));
    el[name]=10;
    values.push(el[name]);
    el[name]=null;
    values.push(el.hasAttribute(key),el[name]);
    el[name]='Yes';
    values.push(el.getAttribute(key));
    el[name]=undefined;
    row(name,...values,el.hasAttribute(key),el[name],el.getAttributeNames());
  }
  el.role='button';
  el.ariaLabel='신청';
  el.ariaDisabled=true;
  el.ariaPressed='mixed';
  row('동시 지정',el.getAttributeNames(),el.role,el.ariaLabel,el.ariaDisabled,el.ariaPressed);
  const copy=el.cloneNode(true);
  el.setAttribute('ARIA-LABEL','수정');
  el.removeAttribute('ROLE');
  row('복제와 변경',el.role,copy.role,el.ariaLabel,copy.ariaLabel,copy.isEqualNode(el));
  const {get,set}=descriptor('ariaLabel');
  const text=document.createTextNode('글');
  let calls=0;
  const input={toString(){calls++;el.ariaLabel='중간';return '후속';}};
  row('수신자',err(()=>get.call(text)),err(()=>get.call(document)),err(()=>set.call({},input)),
    err(()=>set.call(null,input)),calls,'ariaLabel' in text,'ariaLabel' in document);
  row('인수',err(()=>set.call(el)),err(()=>set.call(el,Symbol())),el.ariaLabel);
  row('문자 변환',set.call(el,input)===undefined,calls,el.getAttribute('aria-label'));
  row('변환 오류',err(()=>{el.ariaLabel={toString(){el.ariaLabel='유지';throw new RangeError();}};}),
    el.getAttribute('aria-label'));
  const other=document.createElement('span');
  Object.defineProperties(other,{
    getAttribute:{get(){throw Error('읽기');}},
    setAttribute:{get(){throw Error('쓰기');}},
    removeAttribute:{get(){throw Error('삭제');}},
  });
  other.ariaLabel=0n;
  row('사용자 프로퍼티',other.ariaLabel,proto.getAttribute.call(other,'aria-label'));
  other.ariaLabel=null;
  row('값 제거',other.ariaLabel,other.hasAttributes());
  return {checks,later(){
    row('다음 작업',get.call(el),copy.ariaLabel,copy.role,other.ariaLabel,el.getAttributeNames());
  }};
}
