// 숫자 입력의 문자열 원문, 숫자 읽기, 종류 전환과 복제를 같은 순서로 대조한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {inputReference} from './input-reference.mjs';

function inspectNumbers(){
  const rows=[];
  const create=()=>document.createElement('input');
  const access=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'valueAsNumber');
  const num=n=>Object.is(n,-0)?'-0':String(n);
  function state(x){
    return [x.type,x.value,num(x.valueAsNumber),x.defaultValue,x.selectionStart,x.selectionEnd];
  }
  function attempt(f){
    try{f();return '';}catch(error){return error.name;}
  }
  const literals=['+1',' 3','4 ','\n2','1\r\n2','2.','-0','-0.0','-.0','-01','01','.1','+.2',
    '-1.3E+2','1.e2','-1.e+3','1e03','1e309','1e308','1e-700','-1e-700','0e9999',
    '1.000000000000001','1.7976931348623157e308','1.7976931348623158e308','1.7976931348623159e308',
    '5e-324','4e-324','1e-324','-3e-324','0x1','Infinity','00000.0','012345678901234567890123456789',
    '', '0','-','+','-.','1e-','2e','.e1','0b10','-0x1','1n','1_2','3,7','３','4\u0000','5\udfff',
    '\f1','2\n','1\u00a0','NaN','0e+99999999999999999999999','-000.1e-1000000000000000000000'];
  for(const [i,v] of literals.entries()){
    const x=create();
    x.type='NUMBER';
    x.defaultValue='8';
    x.value=v;
    const y=x.cloneNode(true);
    y.defaultValue='90';
    rows.push(['literal-'+i,v,state(x),state(y)]);
  }
  const values=[0,-0,NaN,Infinity,-Infinity,1e-7,1e-6,1e+21,0.1+0.2,Number.MIN_VALUE,Number.MAX_VALUE,
    null,undefined,' 7.0 ','no','0x2',{},Symbol(),2n];
  for(const [i,v] of values.entries()){
    const x=create();
    x.type='number';
    x.defaultValue='42';
    const error=attempt(()=>{x.valueAsNumber=v;});
    const before=state(x);
    x.defaultValue='11';
    rows.push(['assign-'+i,error,before,state(x)]);
  }
  for(const from of ['text','url','email','number','hidden','file','radio']){
    for(const [i,raw] of ['1\n2',' 7 ','5','bad','-0',''].entries()){
      const x=create();
      x.type=from;
      x.defaultValue=raw;
      x.type='NuMbEr';
      const y=x.cloneNode(false);
      const original=state(x),copy=state(y);
      x.type='text';
      y.removeAttribute('type');
      const z=x.cloneNode(true);
      const reset=[x.value,y.value,z.value];
      x.defaultValue=raw;
      const again=x.value;
      x.defaultValue='9';
      y.defaultValue='8';
      z.defaultValue='7';
      rows.push(['switch-'+from+'-'+i,original,copy,reset,again,x.value,y.value,z.value]);
    }
  }
  for(const [i,raw] of [' 5 ','1.2e3','a','1\n2','-3.5'].entries()){
    const x=create();
    x.defaultValue='old';
    x.value=raw;
    x.type='number';
    const y=x.cloneNode(true);
    const before=state(x);
    x.type='hidden';
    y.type='text';
    y.defaultValue='new';
    rows.push(['edited-'+i,before,x.value,x.defaultValue,y.value,x.getAttributeNames()]);
  }
  for(const kind of ['text','email','file','button','radio']){
    const x=create();
    x.type=kind;
    rows.push(['other-'+kind,num(x.valueAsNumber),...[NaN,0,Infinity,2n].map(v=>attempt(()=>{x.valueAsNumber=v;}))]);
  }
  const x=create();
  let calls=0;
  x.valueAsNumber={valueOf(){calls++;x.type='number';return -2.5;}};
  rows.push(['convert-number',calls,state(x)]);
  const error=attempt(()=>{x.valueAsNumber={valueOf(){calls++;x.type='text';return 1;}};});
  rows.push(['convert-text',calls,error,state(x)]);
  x.value={toString(){calls++;x.type='number';return ' 1';}};
  rows.push(['convert-value',calls,state(x)]);
  rows.push(['brand',attempt(()=>access.get.call({})),attempt(()=>access.set.call({},1))]);
  const y=create();y.type='number';
  let events=0;
  for(const name of ['change','input','invalid','select'])y.addEventListener(name,()=>events++);
  Object.defineProperties(y,{value:{get(){throw Error('value');},set(){throw Error('value');}},
    type:{get(){throw Error('type');}},getAttribute:{value(){throw Error('attribute');}}});
  y.valueAsNumber=7;
  rows.push(['shadow',events,num(y.valueAsNumber),y.defaultValue]);
  return rows;
}

const [mode,path]=process.argv.slice(2);
assert.ok(path);
if(mode==='chrome'){
  await inputReference(path,'()=>({userAgent:navigator.userAgent,compat:document.compatMode,rows:('+
    inspectNumbers+')()})');
}else{
  assert.equal(mode,'session');
  const saved=JSON.parse(readFileSync(new URL(
    '../../../spec/internal/evidence/u06-number-value-2027-01-01/chrome.json',import.meta.url)));
  assert.equal(saved.compat,'CSS1Compat');
  assert.equal(saved.rows.length,132);
  writeFileSync(path,'(()=>{const want='+JSON.stringify(saved.rows)+';const got=('+inspectNumbers+')();\n'+
    'if(got.length!==want.length) throw Error("length");\n'+
    'for(let i=0;i<want.length;i++) if(JSON.stringify(got[i])!==JSON.stringify(want[i])) '+
    'throw Error(JSON.stringify([want[i],got[i]]));})();\n',{flag:'wx'});
}
