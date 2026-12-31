// 같은 입력의 현재 상태와 검사 직후 호출되는 이벤트를 구별한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {randomUUID} from 'node:crypto';
import {writeFileSync} from 'node:fs';
import {setTimeout as sleep} from 'node:timers/promises';

function observe(){
  const rows={};
  const x=document.createElement('input');
  const old=x.validity;
  const state=(key,input=x)=>{
    const v=input===x?old:input.validity;
    rows[key]=[input.willValidate,v.valueMissing,v.valid,input.matches(':valid'),input.matches(':invalid'),
      input.checkValidity(),input.matches(':required'),input.validity===v].map(Number).join('');
  };
  state('empty');
  x.setAttribute('required','false');
  state('detached');
  const parent=document.createElement('div');
  document.body.append(parent);
  parent.append(x);
  state('missing');
  const events=[];
  const record=(e)=>{
    const who=e.currentTarget===x?'field':'parent';
    events.push([who,e.type,e.target===x,e.eventPhase,e.isTrusted,e.bubbles,e.cancelable,e.composed,e.defaultPrevented]);
  };
  parent.addEventListener('invalid',record,true);
  parent.addEventListener('invalid',record);
  x.addEventListener('invalid',e=>{record(e);e.preventDefault();x.value='7';},{once:true});
  x.addEventListener('invalid',record);
  const results=[x.checkValidity(),x.checkValidity()];
  parent.removeEventListener('invalid',record,true);
  parent.removeEventListener('invalid',record);
  x.removeEventListener('invalid',record);
  state('filled');
  for(const [key,val] of [['space',' '],['line','\r\n'],['zero','0'],['emoji','😀'],['clear','']]){
    x.value=val;state(key);
  }
  x.readOnly=true;state('locked');
  x.disabled=true;state('both');
  x.readOnly=false;state('disabled');
  x.disabled=false;state('restored');
  const fieldset=document.createElement('fieldset');
  const title=document.createElement('legend');
  parent.append(fieldset);
  fieldset.append(title,x);
  fieldset.disabled=true;
  state('fieldset');
  title.append(x);
  state('legend');
  const list=document.createElement('datalist');
  parent.append(list);
  list.append(x);
  state('datalist');
  parent.append(x);
  for(const kind of ['TeXt','search','tel','password','unknown']){
    x.type=kind;
    state(kind);
    x.value='a';
    state(kind+' filled');
    x.value='';
  }
  x.type='text';x.required=false;
  state('optional');
  const names=['willValidate','validity','checkValidity'];
  const describe=(proto,key)=>{
    const d=Object.getOwnPropertyDescriptor(proto,key);
    const fn=d.get||d.value;
    let error;
    try{fn.call({});}catch(e){error=e.name;}
    return [key,d.enumerable,d.configurable,!!d.set,fn.name,fn.length,error];
  };
  const descriptors=names.map(key=>describe(HTMLInputElement.prototype,key));
  for(const key of ['valueMissing','valid'])descriptors.push(describe(ValidityState.prototype,key));
  let constructor;
  try{new ValidityState();}catch(e){constructor=e.name;}
  return {userAgent:navigator.userAgent,compat:document.compatMode,rows,events,results,descriptors,
    identity:[Object.prototype.toString.call(old),old instanceof ValidityState,constructor,
      old!==document.createElement('input').validity]};
}

const [out]=process.argv.slice(2);
assert.ok(out);
const session='spinon-validity-'+randomUUID();
const bin=process.env.AGENT_BROWSER_BIN||'agent-browser';
const run=(...args)=>execFileSync(bin,args,{encoding:'utf8',timeout:30000});
const active=()=>JSON.parse(run('session','list','--json')).data.sessions.includes(session);
assert.ok(!active());
try {
  run('--session',session,'open','data:text/html,<!doctype html><body></body>');
  assert.ok(active());
  const data=JSON.parse(run('--session',session,'eval','('+observe+')()'));
  assert.equal(data.compat,'CSS1Compat');
  writeFileSync(out,JSON.stringify(data,null,2)+'\n',{flag:'wx'});
} finally {
  run('--session',session,'close');
  for(let i=0;i<30&&active();i++)await sleep(100);
  assert.ok(!active());
}
