// 지원하는 입력 종류와 속성이 있어도 두 선택자에 모두 해당하지 않는 경우를 구별한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {randomUUID} from 'node:crypto';
import {writeFileSync} from 'node:fs';
import {setTimeout as sleep} from 'node:timers/promises';

function observe(){
  const rows={};
  const state=x=>[':required',':optional','[required]'].map(s=>Number(x.matches(s))).join('');
  const types=['text','search','tel','url','email','password','date','month','week','time',
    'datetime-local','number','range','color','checkbox','radio','file','submit','image',
    'reset','button','hidden','unknown','HIDDEN',' hidden ','TeXt'];
  function add(tag='input',attrs={},ns){
    const x=ns?document.createElementNS(ns,tag):document.createElement(tag);
    for(const [name,value] of Object.entries(attrs))x.setAttribute(name,value);
    document.body.append(x);
    return x;
  }
  function sample(key,x){
    const list=[state(x)];
    x.setAttribute('required','false');
    list.push(state(x));
    x.removeAttribute('required');
    list.push(state(x));
    x.setAttribute('required','');
    list.push(state(x));
    rows[key]=list;
  }
  for(const type of types)sample('type='+type,add('input',{type}));
  for(const tag of ['input','select','textarea','button','fieldset','option','optgroup','output',
    'object','meter','progress','datalist','form','div']){
    sample(tag,add(tag));
    sample(tag+' disabled',add(tag,{disabled:''}));
    sample(tag+' readonly',add(tag,{readonly:''}));
  }
  sample('foreign',add('input',{},'urn:foreign'));
  const other=add();
  other.setAttributeNS('urn:foreign','f:required','');
  rows.namespaced=[state(other)];
  const a=add('input',{type:'radio',name:'same',required:''});
  const b=add('input',{type:'radio',name:'same'});
  const c=add('input',{type:'radio',name:'Same'});
  rows.radioGroup=[a,b,c].map(state);
  a.required=false;
  rows.radioCleared=[a,b,c].map(state);
  return {userAgent:navigator.userAgent,compat:document.compatMode,rows};
}

const [out]=process.argv.slice(2);
assert.ok(out);
const session='spinon-required-'+randomUUID();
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
