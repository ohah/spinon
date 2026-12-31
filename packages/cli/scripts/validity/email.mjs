// Chrome과 모바일 V8에서 같은 현재 값과 유효성 객체를 관찰한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {inputReference} from '../input-reference.mjs';

function inspectEmailValidity() {
  const rows=[];
  const field=document.createElement('input');
  const first=field.validity;
  function state(label,x=field){
    const v=x===field?first:x.validity;
    const message=x.validationMessage;
    const flags=[x.willValidate,v.valueMissing,v.typeMismatch,v.customError,v.valid,
      x.matches(':valid'),x.matches(':invalid'),x.checkValidity(),x.validity===v];
    const value=x.value;
    rows.push([label,flags.map(Number).join(''),v.customError?message:message?'default':'',
      Array.from({length:value.length},(_,i)=>value.charCodeAt(i))]);
  }
  field.setAttribute('type','EmAiL');
  state('optional');
  field.required=true;
  field.defaultValue=' \r\t\n ';
  state('missing');
  field.defaultValue=' a@b , c@d ';
  state('single');
  field.multiple=true;
  state('list');
  field.defaultValue='other@host';
  state('dirty-list');
  field.multiple=false;
  state('single-again');
  field.defaultValue='next';
  state('dirty-single');
  for(const [label,text] of [
    ['empty',''],['space','\n \t\f\r'],['no-at','localhost'],['two-at','a@b@c'],
    ['no-domain','a@'],['no-local','@aa'],['label','a@a'],['case',' A@BoB.org '],
    ['digits','0@0.1'],['plus','me+test@my-example.org'],['dot','.@a'],
    ['dots','.a..@a'],['symbols',"!#$%&'*+-/=?^_`{|}~@x"],['quoted','"a"@b'],
    ['brackets','a@[::1]'],['port','a@b:12'],['ip','x@127.0.0.256'],
    ['underscores','abc@a_b'],['dash','user@-b'],['last-dash','a@b-.c'],
    ['dot-host','x@y.'],['empty-label','x@y..z'],['dot-first','x@.x'],
    ['lines',' \ta\r\n@e\nxa\rmple.org \f'],['tab','a@\tb'],['nul','a@\0b'],
    ['control','\va@b'],['nbsp','a@b\xa0'],['wide','a@b\u3000'],
    ['unicode','한@b'],['idn','a@한글.한국'],['punycode','a@xn--bj0bj06e.kr'],
    ['bad-local','\ud800@host'],['bad-host','a@\udfff'],['pair','\ud83d\udca1@b'],
    ['63','a@'+'b'.repeat(63)],['64','a@'+'b'.repeat(64)],
    ['long-local','a'.repeat(70)+'@b'],['long-host','x@'+'a.'.repeat(130)+'b'],
    ['comma','a@b,c@d'],
  ]){
    field.value=text;
    state(label);
  }
  field.setAttribute('multiple','false');
  for(const [label,text] of [
    ['multi-empty',''],['multi-space',' \n \t '],['comma-only',' , '],
    ['leading',',a@b'],['trailing','a@b, '],['holes','a@b, \n, c@d'],
    ['list-one',' \fuser@host '],['list-ok',' a\n@b , \r c@d , e@f\t'],
    ['list-bad','a@b,cancel,e@f'],['semi','a@b;c@d'],['list-tab','a@b, c\t@d '],
    ['list-wide','a@b, \xa0c@d '],['list-idn','a@b, x@한글.한국 '],
    ['list-pair','a@b, \ud800@d'],['malformed',' a@b, nope '],
  ]){
    field.value=text;
    state(label);
  }
  field.setCustomValidity('주소를 확인하세요.');
  state('custom');
  state('copy',field.cloneNode(true));
  field.disabled=true;
  state('disabled');
  field.disabled=false;
  field.readOnly=true;
  state('readonly');
  field.readOnly=false;
  field.setCustomValidity('');
  const outer=document.createElement('fieldset'),legend=document.createElement('legend');
  outer.setAttribute('disabled','');
  outer.appendChild(legend);
  outer.appendChild(field);
  state('fieldset');
  legend.appendChild(field);
  state('legend');
  document.createElement('datalist').appendChild(field);
  state('datalist');
  field.parentNode.removeChild(field);
  const events=[];
  field.addEventListener('invalid',event=>{
    events.push([event.isTrusted,event.bubbles,event.cancelable,event.target===field,first.typeMismatch]);
    event.preventDefault();
    field.value='a@b , c@d';
  });
  rows.push(['events',field.checkValidity(),field.checkValidity(),events]);
  state('repaired');
  for(const mode of ['pre','order','post','same','remove','text','url','rewrite','absent']){
    const x=document.createElement('input');
    const raw='  a@b , c@d \n';
    if(mode==='order')x.type='text';
    if(mode!=='post'&&mode!=='absent')x.multiple=true;
    x.defaultValue=raw;
    x.type='email';
    if(mode==='post')x.multiple=true;
    if(mode==='same')x.setAttribute('multiple','');
    if(mode==='remove')x.removeAttribute('multiple');
    if(mode==='text'||mode==='absent'||mode==='rewrite'){
      x.type='text';
      x.multiple=false;
      if(mode==='absent')x.removeAttribute('type');
      if(mode==='rewrite')x.defaultValue=raw;
    }
    if(mode==='url')x.type='url';
    const y=x.cloneNode(true);
    const info=z=>[z.type,z.multiple,z.value,z.defaultValue,z.selectionStart===null];
    const before=[info(x),info(y)];
    for(const f of [x,y])f.defaultValue='  d@e , b@c \t';
    rows.push([mode,...before,info(x),info(y)]);
  }
  return rows;
}

const [mode,path]=process.argv.slice(2);
assert.ok(path);
if(mode==='chrome'){
  await inputReference(path,'()=>({userAgent:navigator.userAgent,compat:document.compatMode,rows:('+
    inspectEmailValidity+')()})');
}else{
  assert.equal(mode,'session');
  const saved=JSON.parse(readFileSync(new URL(
    '../../../../spec/internal/evidence/c20-email-validity-2027-01-01/chrome.json',import.meta.url)));
  assert.equal(saved.compat,'CSS1Compat');
  assert.equal(saved.rows.length,80);
  writeFileSync(path,'(()=>{const want='+JSON.stringify(saved.rows)+';const got=('+
    inspectEmailValidity+')();\n'+
    'if(got.length!==want.length) throw Error("length");\n'+
    'for(let i=0;i<want.length;i++) if(JSON.stringify(got[i])!==JSON.stringify(want[i])) '+
    'throw Error(JSON.stringify([want[i],got[i]]));})();\n',{flag:'wx'});
}
