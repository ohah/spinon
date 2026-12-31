// Chrome과 모바일에서 같은 함수로 선택, 범위 교체와 입력 종류 변경을 관찰한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {inputReference} from './input-reference.mjs';

function observe(){
  const rows=[];
  function field(kind){
    const x=document.createElement('input');
    if(kind!==null)x.setAttribute('type',kind);
    x.placeholder='입력';
    return x;
  }
  function position(x){
    return [x.selectionStart,x.selectionEnd,x.selectionDirection];
  }
  function state(id,x){
    rows.push([id,x.getAttribute('type'),x.type,x.getAttribute('value'),x.defaultValue,
      x.value,...position(x),x.matches(':placeholder-shown')]);
  }
  function outcome(fn){
    try{fn();return 'ok';}catch(error){return error.name;}
  }
  const text=[null,'text','SeArCh','TEL','password','Url','','not-an-input',' number ','t\u0130me'];
  for(const [i,kind] of text.entries()){
    const x=field(kind);
    const sample=label=>state(i+'-'+label,x);
    x.defaultValue=' \t\rA\n\ud83d\udca1b\f ';
    sample('initial');
    x.setSelectionRange(1,900,'backward');
    sample('end');
    x.select();
    sample('all');
    x.value='A\ud83d\udca1BC';
    x.selectionEnd=3;
    x.selectionStart=1;
    x.selectionDirection='backward';
    sample('direction');
    x.setRangeText('한\n글');
    sample('replace');
    x.setRangeText(' X ',0,0,'select');
    sample('insert');
    x.setRangeText('  ',1,999,'end');
    sample('short');
    x.value='  \t\n\f ';
    sample('empty');
    x.value=' \u00a0가 \n나\u00a0\t';
    x.setSelectionRange(1,2,'backward');
    x.value=x.value+'\r';
    sample('same');
    x.defaultValue='새 초기값';
    state(i+'-copy',x.cloneNode(true));
  }
  const noSelection='hidden email date month week time datetime-local number range color checkbox radio file submit image reset button';
  for(const kind of noSelection.split(' ')){
    const x=field(kind.toUpperCase());
    rows.push(['unsupported-'+kind,x.type,...position(x),
      outcome(()=>{x.selectionStart=0;}),outcome(()=>{x.selectionEnd=0;}),
      outcome(()=>{x.selectionDirection='backward';}),outcome(()=>x.select()),
      outcome(()=>x.setSelectionRange(0,0)),outcome(()=>x.setRangeText('z',2,1)),...position(x)]);
  }
  for(const [i,kind] of text.slice(0,8).entries()){
    const x=field(kind);
    x.value=' ab cd ';
    x.setSelectionRange(1,4,'backward');
    for(const next of ['search','tel','password','url','text','unknown',null]){
      if(next===null)x.removeAttribute('type');else x.type=next;
      state('change-'+i+'-'+next,x);
    }
  }
  const u=field('url');
  u.defaultValue=' \t \r\n \f';
  state('blank-default',u);
  u.defaultValue=' \turl \f';
  u.setSelectionRange(1,3,'backward');
  u.setRangeText('   ',0,3,'select');
  state('blank-replace',u);
  u.value=' abc ';
  u.setSelectionRange(1,3,'backward');
  u.value='  abc ';
  state('same-url',u);
  u.value=' \v a \v ';
  state('vertical-tab',u);
  const y=field('tel');
  y.value='abcdef';
  rows.push(['argument',outcome(()=>y.setRangeText({toString(){y.type='email';return 'x';}},1,0)),...position(y)]);
  y.type='search';
  y.setSelectionRange(0,4,'backward');
  y.setRangeText({toString(){y.type='url';return '  abc  ';}},0,6,'start');
  state('url-argument',y);
  for(const [i,initial] of [' abc ','abc','   '].entries()){
    const z=field('text');
    z.defaultValue=initial;
    z.setSelectionRange(1,2,'backward');
    z.type='url';
    state('clean-url-'+i,z);
    z.type='tel';
    state('clean-tel-'+i,z);
    z.defaultValue='next';
    state('clean-next-'+i,z);
  }
  for(const [i,kind] of ['email','number','hidden'].entries()){
    const z=field(kind);
    z.defaultValue='123';
    z.type='search';
    state('enter-'+i,z);
    z.setSelectionRange(1,3,'backward');
    z.type=kind;
    z.type='text';
    state('back-'+i,z);
  }
  const w=field('text');
  w.value='a b';
  w.type='url';
  w.setRangeText('\r\n  ',0,1,'preserve');
  state('url-position',w);
  w.value='  ';
  w.defaultValue='after';
  state('url-dirty',w);
  for(const [i,kind] of ['text','url'].entries()){
    const z=field(kind);
    z.defaultValue='  abc  ';
    z.type='url';
    z.type='search';
    state('url-clean-'+i,z);
    const copy=z.cloneNode(false);
    state('url-clean-copy-'+i,copy);
    copy.defaultValue='  NEW  ';
    state('url-copy-next-'+i,copy);
    z.defaultValue=z.defaultValue;
    state('url-self-'+i,z);
  }
  return rows;
}

const [mode,path]=process.argv.slice(2);
assert.ok(path);
if(mode==='chrome'){
  await inputReference(path,'()=>({userAgent:navigator.userAgent,compat:document.compatMode,rows:('+
    observe+')()})');
}else{
  assert.equal(mode,'session');
  const saved=JSON.parse(readFileSync(new URL(
    '../../../spec/internal/evidence/u06-input-kinds-2027-01-01/chrome.json',import.meta.url)));
  assert.equal(saved.compat,'CSS1Compat');
  assert.equal(saved.rows.length,204);
  assert.equal(new Set(saved.rows.map(row=>row[0])).size,saved.rows.length);
  writeFileSync(path,'(()=>{const want='+JSON.stringify(saved.rows)+';const got=('+
    observe+')();\n'+
    'if(got.length!==want.length) throw Error("length");\n'+
    'for(let i=0;i<want.length;i++) if(JSON.stringify(got[i])!==JSON.stringify(want[i])) '+
    'throw Error(JSON.stringify([want[i],got[i]]));})();\n',{flag:'wx'});
}
