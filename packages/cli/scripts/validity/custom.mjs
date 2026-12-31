// 두 모바일 V8 세션과 Chrome에서 같은 함수를 실행한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {inputReference} from '../input-reference.mjs';

function inspectCustomValidity() {
  const rows=[];
  const parent=document.createElement('div');
  const field=document.createElement('input');
  parent.appendChild(field);
  const first=field.validity;
  function state(label,x=field){
    const v=x===field?first:x.validity;
    const message=x.validationMessage;
    const flags=[x.willValidate,v.valueMissing,v.customError,v.valid,
      x.matches(':valid'),x.matches(':invalid'),x.checkValidity(),x.validity===v];
    // 짝 없는 서로게이트까지 비교할 행은 다른 언어의 JSON 해석기에서도 읽을 수 있게 한다.
    const output=label==='unicode'?Array.from({length:message.length},(_,i)=>message.charCodeAt(i)):
      v.customError?message:message?'default':'';
    rows.push([label,flags.map(Number).join(''),output]);
  }
  function failure(fn){
    try{fn();return 'ok';}catch(error){return error.name;}
  }
  state('initial');
  field.required=true;
  state('missing');
  field.setCustomValidity('중복된 이름입니다');
  state('both');
  field.value='A';
  state('filled');
  field.disabled=true;
  state('disabled');
  field.readOnly=true;
  field.disabled=false;
  state('readonly');
  field.readOnly=false;
  state('resume');
  const outer=document.createElement('fieldset'),legend=document.createElement('legend');
  outer.setAttribute('disabled','');
  outer.appendChild(legend);
  outer.appendChild(field);
  state('fieldset');
  legend.appendChild(field);
  state('legend');
  document.createElement('datalist').appendChild(field);
  state('list');
  field.parentNode.removeChild(field);
  state('detached');
  field.required=false;
  const copied=field.cloneNode(true);
  state('clone',copied);
  state('source');
  rows.push(['attribute',field.hasAttribute('customError'),field.hasAttribute('validationMessage')]);
  for(const [key,message] of [
    ['space',' '],['lines','A\rB\r\nC\nD'],['unicode','한\ud83d\udca1\0\ud800끝'],
    ['null',null],['undefined',undefined],['clear',''],
  ]){
    field.setCustomValidity(message);
    state(key);
  }
  const result=field.setCustomValidity({toString(){field.setCustomValidity('inner');return 'outer';}});
  rows.push(['conversion',typeof result,
    failure(()=>field.setCustomValidity()),failure(()=>field.setCustomValidity(Symbol())),
    failure(()=>field.setCustomValidity({toString(){throw new RangeError();}}))]);
  state('preserved');
  parent.appendChild(field);
  const events=[];
  parent.addEventListener('invalid',e=>events.push(['capture',e.eventPhase,e.target===field]),true);
  parent.addEventListener('invalid',()=>events.push(['bubble']));
  field.addEventListener('invalid',e=>{
    events.push(['target',e.eventPhase,e.isTrusted,e.bubbles,e.cancelable,field.validationMessage]);
    e.preventDefault();
    field.setCustomValidity('');
  });
  field.setCustomValidity('once');
  const count=events.length;
  const failed=field.checkValidity();
  const next=field.checkValidity();
  rows.push(['events',count,failed,next,events]);
  state('resolved');
  for(const [proto,key] of [[HTMLInputElement.prototype,'setCustomValidity'],
    [HTMLInputElement.prototype,'validationMessage'],[ValidityState.prototype,'customError']]){
    const d=Object.getOwnPropertyDescriptor(proto,key);
    const fn=d.get||d.value;
    rows.push([key,d.enumerable,d.configurable,!!d.writable,!!d.set,fn.name,fn.length,
      failure(()=>fn.call({},'test'))]);
  }
  return rows;
}

const [mode,path]=process.argv.slice(2);
assert.ok(path);
if(mode==='chrome'){
  await inputReference(path,'()=>({userAgent:navigator.userAgent,compat:document.compatMode,rows:('+
    inspectCustomValidity+')()})');
}else{
  assert.equal(mode,'session');
  const saved=JSON.parse(readFileSync(new URL(
    '../../../../spec/internal/evidence/c20-custom-validity-2026-12-31/chrome.json',import.meta.url)));
  assert.equal(saved.compat,'CSS1Compat');
  assert.equal(saved.rows.length,27);
  writeFileSync(path,'(()=>{const want='+JSON.stringify(saved.rows)+';const got=('+
    inspectCustomValidity+')();\n'+
    'if(got.length!==want.length) throw Error("length");\n'+
    'for(let i=0;i<want.length;i++) if(JSON.stringify(got[i])!==JSON.stringify(want[i])) '+
    'throw Error(JSON.stringify([want[i],got[i]]));})();\n',{flag:'wx'});
}
