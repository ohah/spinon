// 종류가 달라질 때 속성과 별도로 보관하던 현재 값이 어디에 남는지 비교한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {inputReference} from './input-reference.mjs';

function inspectModes(){
  const rows=[];
  function info(x){
    return [x.type,x.value,x.defaultValue,x.getAttribute('value'),x.getAttributeNames(),
      x.selectionStart,x.selectionEnd,x.selectionDirection];
  }
  function write(x,value){
    try{x.value=value;return '';}catch(error){return error.name;}
  }
  for(const kind of ['hidden','button','reset','submit','image','checkbox','radio','file']){
    for(const mode of ['absent','clean','edited','empty','remove','next','same','cleared','list','address']){
      const x=document.createElement('input');
      if(mode!=='absent')x.defaultValue=mode==='cleared'?'':' old\r\n ';
      if(mode==='list'){
        x.multiple=true;
        x.type='email';
        x.value=' a@b , c@d ';
      }else if(mode==='address'){
        x.type='url';
      }else{
        if(['edited','remove','next'].includes(mode))x.value=' A\r\nB\ud800 ';
        if(mode==='empty')x.value='';
        if(mode==='same')x.value=x.value;
        if(mode==='remove')x.removeAttribute('value');
        if(mode==='next')x.defaultValue='later';
      }
      x.setAttribute('TyPe',kind.toUpperCase());
      const y=x.cloneNode(true);
      const a=info(x),b=info(y);
      x.type='text';
      y.removeAttribute('type');
      const c=info(x),d=info(y);
      x.defaultValue='new';
      y.defaultValue='copy';
      rows.push([kind+'-'+mode,a,b,c,d,x.value,y.value]);
    }
    const z=document.createElement('input');
    z.type=kind;
    const states=[info(z)];
    for(const value of ['a\r\nb',null,'','x']){
      z.defaultValue='seed';
      states.push([write(z,value),info(z)]);
    }
    z.removeAttribute('value');
    states.push(info(z));
    rows.push([kind+'-write',...states]);
  }
  const field=document.createElement('input');
  field.value='foo';
  field.type={toString(){field.value='bar';return 'checkbox';}};
  rows.push(['convert-kind',info(field)]);
  field.type='text';
  const error=write(field,{toString(){field.type='file';return 'x';}});
  rows.push(['convert-value',error,info(field)]);
  return rows;
}

const [mode,path]=process.argv.slice(2);
assert.ok(path);
if(mode==='chrome'){
  await inputReference(path,'()=>({userAgent:navigator.userAgent,compat:document.compatMode,rows:('+
    inspectModes+')()})');
}else{
  assert.equal(mode,'session');
  const saved=JSON.parse(readFileSync(new URL(
    '../../../spec/internal/evidence/u06-input-modes-2027-01-01/chrome.json',import.meta.url)));
  assert.equal(saved.compat,'CSS1Compat');
  assert.equal(saved.rows.length,90);
  writeFileSync(path,'(()=>{const want='+JSON.stringify(saved.rows)+';const got=('+
    inspectModes+')();\n'+
    'if(got.length!==want.length) throw Error("length");\n'+
    'for(let i=0;i<want.length;i++) if(JSON.stringify(got[i])!==JSON.stringify(want[i])) '+
    'throw Error(JSON.stringify([want[i],got[i]]));})();\n',{flag:'wx'});
}
