function compareImageDimensions() {
  const checks=[],row=(...v)=>checks.push(v);
  const img=document.createElement('IMG'),proto=globalThis.HTMLImageElement?.prototype;
  const ready=!!(proto&&img instanceof HTMLImageElement&&'naturalWidth' in img);
  row('이미지 크기 제공',ready);
  if(!ready)return checks;
  const probe=fn=>{try{return fn()}catch(e){return e.name}};
  row('생성',img.tagName,img.localName,Object.prototype.toString.call(img),img instanceof Element,
      Object.getPrototypeOf(img)===proto,probe(()=>new HTMLImageElement()));
  row('기본',img.width,img.height,img.naturalWidth,img.naturalHeight,img.alt);
  row('이름공간',document.createElementNS(img.namespaceURI,'img') instanceof HTMLImageElement,
      document.createElementNS(img.namespaceURI,'IMG') instanceof HTMLImageElement);
  for(const key of ['width','height','naturalWidth','naturalHeight','alt']){
    const d=Object.getOwnPropertyDescriptor(proto,key);
    row(key,d.enumerable,d.configurable,typeof d.get,typeof d.set,probe(()=>d.get.call(document.createElement('div'))));
  }
  for(const [key,value] of [['공백',' \t+31.5px'],['백분율','80%'],['음수','-8'],['뒤 문자','2e3'],
      ['범위 끝','4294967295'],['범위 초과','4294967296'],['큰 수','999999999999999999999999'],['기호','+ 4'],['소수','.7']]){
    img.setAttribute('width',value);
    row(key,img.width,img.getAttribute('width'));
  }
  for(const [key,value] of [['정수화',12.75],['부호',-1],['정수 끝',2147483647],['상한',2147483648],
      ['감기',4294967299],['무한대',Infinity],['결측',null]]) {
    img.width=value;
    row(key,img.width,img.getAttribute('width'));
  }
  img.alt=null;
  img.height={valueOf(){img.width=27;return '24.9'}};
  row('변환',img.width,img.height,img.alt,img.getAttribute('height'),img.getAttribute('alt'));
  row('오류',probe(()=>img.width=Symbol()),probe(()=>img.height=3n),img.width,img.height);
  row('읽기 전용',Reflect.set(img,'naturalWidth',15),Reflect.set(img,'naturalHeight',35),img.naturalWidth,img.naturalHeight);
  const clone=img.cloneNode(false);
  clone.alt='복제';
  clone.removeAttribute('height');
  row('복제',clone instanceof HTMLImageElement,clone.width,clone.height,clone.alt,img.alt,img.height);
  return checks;
}

async function compareDom(change) {
  const checks=compareImageDimensions(),row=(...values)=>checks.push(values);
  const box=document.getElementById('box');
  if(!globalThis.HTMLImageElement||!(box instanceof HTMLImageElement)||!('naturalWidth' in box))throw Error('이미지 크기 누락');
  row('종류',box.tagName,box.localName,Object.prototype.toString.call(box),box.alt);
  row('앱 읽기 전용',Reflect.set(box,'naturalWidth',99),Reflect.set(box,'naturalHeight',101));
  const sheet=new CSSStyleSheet(),list=document.adoptedStyleSheets;
  async function observe(key,w,h,nw,nh){
    let data;
    for(let i=0;i<100;i++){
      await new Promise(done=>setTimeout(done,24));
      try{
        const rect=box.getBoundingClientRect();
        data=[box.width,box.height,box.naturalWidth,box.naturalHeight,rect.width,rect.height];
        if(data[0]===w&&data[1]===h&&data[2]===nw&&data[3]===nh)break;
      }catch(e){if(e.name!=='InvalidStateError')throw e;}
    }
    row(key,...data,box.alt,box.getAttribute('width'),box.getAttribute('height'),document.getElementById('box')===box);
  }
  try{
    await observe('초기',72,48,24,16);
    sheet.replaceSync('#box { width: 48px; height: 25px }');
    list.push(sheet);
    await observe('스타일 지정',48,25,24,16);
    sheet.cssRules[0].style.width='54px';
    await observe('너비 편집',54,25,24,16);
    list.length=0;
    await observe('스타일 해제',72,48,24,16);
    change(true);
    await observe('원본 교체',40,24,10,10);
    change(false);
    await observe('원본 복원',72,48,24,16);
    const img=document.createElement('img');
    img.width=42.8;
    img.height=27;
    img.alt='새 그림';
    row('앱 생성',img.width,img.height,img.naturalWidth,img.naturalHeight,img.alt,img.getAttribute('width'));
    const clone=img.cloneNode(false);
    img.removeAttribute('height');
    row('앱 복제',clone instanceof HTMLImageElement,clone.width,clone.height,clone.alt,img.height);
  }finally{list.length=0;change(false);}
  return {checks};
}
