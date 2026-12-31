// Chrome과 모바일 V8에서 같은 현재 값과 유효성 객체를 관찰한다.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {inputReference} from '../input-reference.mjs';

function inspectUrlValidity() {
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
  field.setAttribute('type','UrL');
  state('optional');
  field.required=true;
  field.setAttribute('value',' \r\t\n ');
  state('missing');
  field.setAttribute('value','localhost');
  state('clean');
  field.setAttribute('value',' https://example.org \t');
  state('clean-ok');
  for(const [label,text] of [
    ['empty',''],['tab','\t \n\r\f'],['relative','../file'],['network','//host'],
    ['scheme','https:example.org'],['bad-scheme','2:abc'],['empty-host','https://'],
    ['host-space','https://a b/'],['path-space','https://example.org/a b'],
    ['encoded-space','https://a%20b.org/'],['wide-space','https://a\u3000b/'],
    ['space-port','https://a b:bad/'],['space-ip','http:// a.10/'],
    ['space-ipv6','http://[ :1]/'],['bad-space-escape','https://a% 0/'],
    ['space-opaque','test://a b/'],['escaped-opaque','test://a%20b/'],
    ['space-file','file://a b/'],['space-ws','ws://a b/'],
    ['query-surrogate','http://a/?\udfff'],['hash-surrogate','http://a/#\udfff'],
    ['opaque-surrogate','data:\udfff'],['user-surrogate','http://a\udfff@b/'],
    ['path-char','http://a/\ufffd'],['pair','http://a/\ud83d\udca1'],
    ['bad-port','http://localhost:65536'],['port','http://localhost:65535'],
    ['ipv6','http://[::1]/'],['bad-ipv6','http://[::1/'],['ip','http://256.0.0.1'],
    ['unicode','https://한글.example/길'],['bad-host','https://%zz'],
    ['lines',' \rhttps:\n//exa\tmple.org \t'],['opaque','test:'],['opaque-space','test:a b'],
    ['data','data:text/plain,hello'],['file','file:///tmp'],['mailto','mailto:me@example.org'],
    ['bad-escape','https://example.org/%zz'],['control','\vhttps://example.org\v'],
    ['nul','https://a\0b'],['path-surrogate','https://example.org/\ud800'],
    ['host-surrogate','https://\ud800.org/'],['dirty','bad'],
  ]){
    field.value=text;
    state(label);
  }
  field.setAttribute('value','https://new.example');
  state('dirty-default');
  field.setCustomValidity('다른 주소를 입력하세요.');
  state('custom');
  state('copy',field.cloneNode(true));
  field.disabled=true;
  state('disabled');
  field.disabled=false;
  field.readOnly=true;
  state('readonly');
  field.readOnly=false;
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
  field.setCustomValidity('');
  field.setAttribute('type','search');
  state('search');
  field.setAttribute('type','url');
  state('again');
  const events=[];
  field.addEventListener('invalid',event=>{
    events.push([event.isTrusted,event.bubbles,event.cancelable,event.target===field,first.typeMismatch]);
    event.preventDefault();
    field.value='https://example.org';
  });
  const failed=field.checkValidity();
  const next=field.checkValidity();
  rows.push(['events',failed,next,events]);
  state('repaired');
  const d=Object.getOwnPropertyDescriptor(ValidityState.prototype,'typeMismatch');
  let error;
  try{d.get.call({});}catch(e){error=e.name;}
  rows.push(['getter',d.enumerable,d.configurable,!!d.set,d.get.name,d.get.length,error]);
  return rows;
}

const [mode,path]=process.argv.slice(2);
assert.ok(path);
if(mode==='chrome'){
  await inputReference(path,'()=>({userAgent:navigator.userAgent,compat:document.compatMode,rows:('+
    inspectUrlValidity+')()})');
}else{
  assert.equal(mode,'session');
  const saved=JSON.parse(readFileSync(new URL(
    '../../../../spec/internal/evidence/c20-url-validity-2027-01-01/chrome.json',import.meta.url)));
  assert.equal(saved.compat,'CSS1Compat');
  assert.equal(saved.rows.length,61);
  writeFileSync(path,'(()=>{const want='+JSON.stringify(saved.rows)+';const got=('+
    inspectUrlValidity+')();\n'+
    'if(got.length!==want.length) throw Error("length");\n'+
    'for(let i=0;i<want.length;i++) if(JSON.stringify(got[i])!==JSON.stringify(want[i])) '+
    'throw Error(JSON.stringify([want[i],got[i]]));})();\n',{flag:'wx'});
}
