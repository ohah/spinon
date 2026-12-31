// 두 모바일 V8 세션과 Chrome에서 같은 함수를 실행한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {inputReference} from './input-reference.mjs';

function inspectInput() {
  const rows=[];
  function input() {
    const x=document.createElement('input');
    x.placeholder='이름';
    x.required=true;
    return x;
  }
  function state(key,x) {
    rows.push([key,x.getAttribute('value'),x.defaultValue,x.value,
      x.selectionStart,x.selectionEnd,x.selectionDirection,
      [x.matches('[value]'),x.matches(':placeholder-shown'),x.matches(':invalid'),
        x.validity.valueMissing,x.checkValidity()].map(Number).join('')]);
  }
  const x=input();
  state('empty',x);
  x.defaultValue='ab\r\ncd';
  state('lines',x);
  x.setSelectionRange(1,9,'backward');
  state('clamp',x);
  x.defaultValue='xyz';
  state('short',x);
  x.removeAttribute('value');
  state('remove',x);
  x.setAttribute('value','first');
  state('initial',x);
  x.value='a\ud83d\udca1b\r\nc';
  state('write',x);
  x.setSelectionRange(1,3,'backward');
  x.value=x.value;
  state('repeat',x);
  x.defaultValue='';
  state('dirty-empty',x);
  x.removeAttribute('value');
  state('dirty-remove',x);
  x.setAttribute('value','next');
  state('dirty-next',x);
  x.setRangeText('한');
  state('replace',x);
  const y=x.cloneNode(false);
  state('copy',y);
  y.defaultValue='copy';
  state('copy-default',y);
  y.value=null;
  state('copy-clear',y);
  state('source',x);
  const parent=document.createElement('div');
  parent.appendChild(x);
  const z=parent.cloneNode(true).firstChild;
  state('deep',z);
  z.value='';
  z.defaultValue=null;
  state('null',z);
  const a=input();
  a.value='';
  a.defaultValue='preset';
  state('empty-same',a);
  const b=input();
  b.type='TeXt';
  b.defaultValue='abc';
  b.setSelectionRange(0,2,'backward');
  b.value='a\nbc';
  b.defaultValue='d';
  state('same',b);
  b.setSelectionRange(1,99,'forward');
  state('longer',b);
  const c=input();
  c.setAttribute('value','same');
  c.setRangeText('same',0,4,'select');
  c.defaultValue='new';
  state('same-replace',c);
  const d=input();
  d.defaultValue='preset';
  const f=d.cloneNode(true);
  f.defaultValue='cloned';
  state('clean-copy',f);
  d.defaultValue='\r\n';
  state('line-only',d);
  d.defaultValue=undefined;
  state('undefined',d);
  d.value={toString(){d.defaultValue='inner';return 'outer';}};
  state('convert',d);
  d.value='a\ud800\0b';
  rows.push(['units',Array.from({length:d.value.length},(_,i)=>d.value.charCodeAt(i)),d.defaultValue]);
  const property=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'defaultValue');
  const error=fn=>{try{fn();return 'ok';}catch(e){return e.name;}};
  rows.push(['descriptor',property.enumerable,property.configurable,property.get.name,property.set.name,
    error(()=>property.get.call({})),error(()=>property.set.call({})),error(()=>property.set.call(d)),
    error(()=>d.defaultValue=Symbol()),error(()=>d.value=Symbol())]);
  const g=input();
  g.setSelectionRange(0,0,'backward');
  state('empty-backward',g);
  g.value='';
  state('assigned-empty',g);
  g.value='123';
  g.setSelectionRange(2,2,'backward');
  g.value='123';
  state('assigned-caret',g);
  g.type='number';
  rows.push(['number',g.value,g.defaultValue,g.getAttribute('value'),g.selectionStart]);
  g.type='text';
  state('text-again',g);
  const j=input();
  j.value='';
  const k=j.cloneNode(true);
  k.defaultValue='nonempty';
  state('clone-empty',k);
  const w=input();
  w.defaultValue='xy';
  w.value='xy';
  const v=w.cloneNode(false);
  v.defaultValue='z';
  state('clone-same',v);
  const h=input();
  h.defaultValue='';
  h.setSelectionRange(0,0,'backward');
  h.value='';
  state('initial-empty',h);
  h.setSelectionRange(0,0,'backward');
  h.value='';
  state('repeat-empty',h);
  const m=input();
  m.value='';
  m.setSelectionRange(0,0,'forward');
  m.value='';
  state('again-empty',m);
  const n=input();
  n.defaultValue='abc';
  n.removeAttribute('value');
  n.setSelectionRange(0,0,'backward');
  n.value='';
  state('removed-empty',n);
  return rows;
}

const [mode,path]=process.argv.slice(2);
assert.ok(path);
if(mode==='chrome'){
  await inputReference(path,'()=>({userAgent:navigator.userAgent,compat:document.compatMode,rows:('+
    inspectInput+')()})');
}else{
  assert.equal(mode,'session');
  const saved=JSON.parse(readFileSync(new URL(
    '../../../spec/internal/evidence/u06-input-default-value-2027-01-01/chrome.json',import.meta.url)));
  assert.equal(saved.compat,'CSS1Compat');
  assert.equal(saved.rows.length,39);
  writeFileSync(path,'(()=>{const want='+JSON.stringify(saved.rows)+';const got=('+
    inspectInput+')();\n'+
    'if(got.length!==want.length) throw Error("length");\n'+
    'for(let i=0;i<want.length;i++) if(JSON.stringify(got[i])!==JSON.stringify(want[i])) '+
    'throw Error(JSON.stringify([want[i],got[i]]));})();\n',{flag:'wx'});
}
