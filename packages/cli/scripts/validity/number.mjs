// 같은 순서로 범위·간격과 검사 대상, 선택자, 이벤트를 관찰한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {inputReference} from '../input-reference.mjs';

function inspectNumbers(){
  const rows=[];
  const field=document.createElement('input');
  const first=field.validity;
  function state(label,x=field){
    const v=x===field?first:x.validity;
    const message=x.validationMessage;
    const flags=[x.willValidate,v.valueMissing,v.typeMismatch,v.customError,v.rangeUnderflow,
      v.rangeOverflow,v.stepMismatch,v.badInput,v.valid,x.matches(':valid'),x.matches(':invalid'),
      x.matches(':in-range'),x.matches(':out-of-range'),x.checkValidity(),v===x.validity];
    rows.push([label,x.value,x.defaultValue,x.min,x.max,x.step,flags.map(Number).join(''),
      v.customError?message:message?'default':'']);
  }
  field.type='NuMbEr';
  state('optional');
  field.required=true;
  field.min='-0.5';
  field.max='1.5';
  state('empty');
  field.required=false;
  field.defaultValue='0.25';
  state('clean');
  field.value='1.5';
  state('edited');
  field.defaultValue='2.5';
  state('changed-default');
  field.removeAttribute('min');
  state('default-base');
  field.defaultValue='-0.25';
  state('new-base');
  field.step='0.25';
  state('quarter');
  field.valueAsNumber=2;
  state('overflow');
  field.min='3';
  state('reversed');
  field.setCustomValidity('숫자를 다시 확인하세요');
  state('custom');
  field.disabled=true;
  state('disabled');
  field.disabled=false;
  field.readOnly=true;
  state('readonly');
  field.readOnly=false;
  field.setCustomValidity('');
  field.setAttribute('pattern','[a-z]');
  field.minLength=8;
  state('ignored');
  field.removeAttribute('pattern');
  field.removeAttribute('minlength');
  const outer=document.createElement('fieldset');
  const legend=document.createElement('legend');
  outer.disabled=true;
  outer.appendChild(legend);
  outer.appendChild(field);
  state('fieldset');
  legend.appendChild(field);
  state('legend');
  document.createElement('datalist').appendChild(field);
  state('datalist');
  field.parentNode.removeChild(field);
  field.type='text';
  state('text');
  field.type='number';
  state('back');
  field.max='4';
  const events=[];
  field.addEventListener('invalid',event=>{
    events.push([event.isTrusted,event.bubbles,event.cancelable,event.target===field,first.rangeUnderflow]);
    event.preventDefault();
    field.valueAsNumber=3;
  });
  rows.push(['events',field.checkValidity(),field.checkValidity(),events]);
  state('repaired');

  const x=document.createElement('input');
  x.type='number';
  function test(label,value,min='',max='',step='',base=''){
    x.min=min; x.max=max; x.step=step;
    x.defaultValue=base;
    x.value=value;
    state(label,x);
  }
  for(const [i,limit] of ['+2','2.','2e0','1.e1',' 2','2 ','02','0x2','2\n','2.99',
    '-1e-700','0.2','3.4','1e309','0','any','-2','-0','.1'].entries()){
    test('min-'+i,'1',limit,'','any');
    test('max-'+i,'1','',limit,'any');
    test('step-'+i,'1.25','','',limit,'0.25');
  }
  for(const [i,value] of ['','+5','-1','0','.1','.3','-0.3','0.30000001','0.30000000000000004',
    '0.3000000000000001','0.3000001','1e-30','1e-700','1e18','1e23','1.001e301'].entries()){
    test('fraction-'+i,value,'','','0.1');
  }
  for(const [i,value] of ['0.00000004','0.00000008','0.99999994','0.99999995','1.0000000596046447',
    '1.0000000596046448','1.00000000000001','1.000000000000000001','1.0000000000000001',
    '-1e-700','1e-320','1e307','1.7976931348623157e308'].entries()){
    test('edge-'+i,value,'1','1');
  }
  for(const [i,args] of [
    ['9007199254740993','','9007199254740992','any'],
    ['9007199254740992','9007199254740993','','any'],
    ['1.1','1.2','1.3','0.1'],['-3.2','-2.5','3.0','0.5'],
    ['2.1','','','2','0.1'],['2.1','0.3','','2','0.1'],
    ['2.1','bad','','2','0.1'],['2.1','bad','','2',' 0.1 '],
    ['1.1','1','2','ANY'],['1.1','1','2',' any '],['1.1','1','2','aNy'],
    ['0.1','','','0.0000000001'],['0.1','0.00000001','','1e-7'],
    ['1e+300','-1e+300','','1e+300'],['0.1','','','3e-310'],['1e-700','','0','any'],
    ['-1e-700','0','','any'],['-0','0','0','any'],['1e+309','0','1','any'],
    ['1.2','0','3','0.1','0.11'],['.6','.1','1','0.5','0.4'],
  ].entries())test('mixed-'+i,...args);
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
    '../../../../spec/internal/evidence/c20-number-validity-2027-01-01/chrome.json',import.meta.url)));
  assert.equal(saved.compat,'CSS1Compat');
  assert.equal(saved.rows.length,128);
  writeFileSync(path,'(()=>{const want='+JSON.stringify(saved.rows)+';const got=('+inspectNumbers+')();\n'+
    'if(got.length!==want.length) throw Error("length");\n'+
    'for(let i=0;i<want.length;i++) if(JSON.stringify(got[i])!==JSON.stringify(want[i])) '+
    'throw Error(JSON.stringify([want[i],got[i]]));})();\n',{flag:'wx'});
}
