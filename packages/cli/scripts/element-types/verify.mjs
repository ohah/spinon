// 보관한 관찰과 세션 기록을 검사한다. 로그에 적힌 명령이나 경로는 실행 입력으로 쓰지 않는다.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {handlers,checkBinaries,listenerRun} from './verify-handlers.mjs';

function counts(data,expected){
  for(const [key,size] of Object.entries(expected)){
    assert.ok(Array.isArray(data[key]),key);
    assert.equal(data[key].length,size,key);
  }
}

function element(data){
  const tags=['div','span','p','button','a','ul','li','input','img','style'];
  const classes=['Div','Span','Paragraph','Button','Anchor','UList','LI','Input','Image','Style'];
  assert.deepEqual(data.text,[true,false,'[object Text]']);
  assert.deepEqual(data.rows,tags.map((tag,i)=>{
    const name='HTML'+classes[i]+'Element';
    const mask=tags.map(other=>Number(tag===other)).join('');
    return {tag,name,length:0,parent:true,construct:'TypeError',direct:'TypeError',replaced:true,
      references:[true,true,true],global:[false,true,true],marker:[name,false,true,false],
      other:[tag.toUpperCase(),false,true],
      nodes:Array(5).fill([tag,'[object '+name+']',true,true,true,mask])};
  }));
}

function attributes(data){
  counts(data,{cases:788,descriptors:41,copies:41,shadow:41,buttons:26});
  const names=data.descriptors.map(r=>r[0]);
  assert.equal(new Set(names).size,41);
  for(const rows of [data.copies,data.shadow,data.cases.filter(r=>r[1]==='initial')]){
    assert.deepEqual(rows.map(r=>r[0]),names);
  }
  const flags=['button.disabled','button.formNoValidate','img.isMap','ul.compact'];
  for(const id of flags)assert.ok(names.includes(id));
  for(const [i,id] of names.entries()){
    const cases=data.cases.filter(r=>r[0]===id);
    assert.deepEqual(cases.slice(0,5).map(r=>r[1]),['initial','none','empty','raw','remove']);
    if(flags.includes(id)){
      for(const [,,status,value,raw] of cases){
        assert.equal(value,raw!==null,id);
        assert.ok(status==='ok'||status==='TypeError');
      }
    }
    const pair=cases.at(-1).slice(3);
    assert.deepEqual(data.copies[i],[id,...pair,cases[0][3],...pair]);
  }
}

function address(data){
  counts(data,{addresses:34,changes:132,descriptors:13,errors:11,shadow:4});
  // Node URL로 보관한 속성 원문에서 각 부분을 다시 계산한다.
  function parts(raw){
    const u=raw===null?null:URL.parse(raw,'about:blank');
    return u?[u.href,u.href,u.origin,u.protocol,u.username,u.password,u.host,u.hostname,u.port,u.pathname,u.search,u.hash]:
      [raw??'',raw??'','',':','','','','','','','',''];
  }
  for(const [i,[mode,value,...actual]] of data.addresses.entries()){
    assert.equal(mode,i<16?'attr':i%2?'clone':'set');
    const raw=mode==='attr'?value:JSON.parse(value).toWellFormed();
    const src=raw===null?'':URL.parse(raw,'about:blank')?.href??raw.replace(/^[\t\n\f\r ]+|[\t\n\f\r ]+$/g,'');
    assert.deepEqual(actual,[raw,...parts(raw),raw,src,...(mode==='clone'?['',':','']:[])]);
  }
  for(const [,,,status,raw,...actual] of data.changes){
    assert.equal(status,'ok');
    assert.deepEqual(actual,parts(raw));
  }
  assert.equal(data.changes[0][4],'http://first:pw@example.org/b?lang=ko#link');
}

function relations(data){
  counts(data,{mutations:25,supported:72,failures:12,descriptors:3,clone:6,shadow:4,forward:2,text:18});
  const split=value=>[...new Set(value.split(/[\t\n\f\r ]+/).filter(Boolean))];
  for(const row of data.mutations){
    const [label,result,,attr]=row,classes=row[13];
    const rel=attr??'',tokens=split(rel);
    assert.deepEqual(row,[label,result,rel,attr,rel,rel,tokens.length,
      tokens[0]??null,tokens[1]??null,tokens,Object.keys(tokens),[...tokens.entries()],true,classes,split(classes),'/help']);
  }
  const original=data.mutations[2][9];
  for(const [name,valid,contains,error] of data.supported){
    assert.equal(valid,['noopener','noreferrer','opener'].includes(name.toLowerCase()));
    assert.equal(contains,original.includes(name));
    assert.deepEqual(error,['error','TypeError']);
  }
  assert.deepEqual(data.text.slice(5,11).map(row=>row[2]),['새 본문','null','undefined','false','123','']);
  assert.deepEqual(data.text[12].slice(0,3),['대입 Symbol()','TypeError','원문']);
}

function click(data){
  const tags=['div','button','span','input','img','p','a','ul','li'];
  const control=tag=>tag==='button'||tag==='input';
  assert.deepEqual(data.descriptor,[true,true,true,'click',0]);
  assert.deepEqual(data.elements,tags.map(tag=>{
    const n=control(tag)?1:2;
    return [tag,true,1,n,n+1,true,true,true,0,0];
  }));
  assert.deepEqual(data.events,tags.map(tag=>[tag,'click','PointerEvent',true,true,true,false,true,true,true,
     0,1,true,0,0,0,0,0,0,-1,'',false,1,1,0,0,true,true,2,1]));
  assert.deepEqual(data.groups,['첫 제목','다음 제목','본문'].flatMap(place=>
    ['button','input','a','span'].map(tag=>{
      const n=place!=='첫 제목'&&control(tag)?0:1;
      return [place,tag,n,n+1];
    })));
  assert.deepEqual(data.invalid,Array(4).fill('TypeError'));
  assert.deepEqual(data.recursion,['a','b',true,'a','b',true]);
  assert.deepEqual(data.moving,[['button','div'],'이전','현재']);
  assert.deepEqual(data.shadow,['구분',[true,false]]);
  const labels=['부모 캡처','대상 캡처','대상','다음','부모 버블'];
  const orders={cancel:'01234',capture:'0',target:'0123',immediate:'012',once:'012340134'};
  assert.deepEqual(data.propagation,Object.entries(orders).map(([mode,order])=>{
    const calls=Array.from(order,Number).map(i=>[labels[i],[1,2,2,2,3][i],mode==='cancel'&&i>2,
      true,i>0&&i<4,['button','div']]);
    return [mode,calls,true,0,0,mode==='cancel'];
  }));
}

const inputs={
  element:{name:'element-types',check:element,extra:['input'],files:39,tests:[[3,2],[3,0],[61,17],[61,0]]},
  attributes:{name:'html-attributes',check:attributes,extra:['element','input'],files:42,tests:[[6,3],[6,0],[64,0]]},
  address:{name:'link-address',check:address,extra:['attributes','element','input'],files:51,tests:[[6,3],[6,0],[67,0]]},
  relations:{name:'link-relations',check:relations,extra:['address','attributes'],files:50,tests:[[92,7],[92,0],[71,0]]},
  handlers:{name:'event-handlers',check:handlers,extra:['click','relations'],files:58,tests:[[9,5],[9,0],[80,0],[6,0],[2,0]]},
  click:{name:'script-click',check:click,extra:['relations','address'],files:52,tests:[[10,4],[10,0],[75,0]]},
};
const environments=[['ios','iOS 26.2 Simulator arm64'],['android','Android API 37 AVD arm64-v8a']];
const digest=bytes=>createHash('sha256').update(bytes).digest('hex');

function verify(kind,dir){
  assert.ok(Object.hasOwn(inputs,kind));
  const {name,check,extra,files,tests}=inputs[kind];
  const hasHandlers=kind==='handlers';
  const base=(kind==='click'||hasHandlers?'j12-':'r01-')+name+'-2026-12-31';
  const raw=readFileSync(join(dir,'chrome.json'));
  const chrome=JSON.parse(raw);
  assert.equal(chrome.compat,'CSS1Compat');
  assert.match(chrome.userAgent,/ HeadlessChrome\/159\.0\.0\.0 /);
  check(chrome);

  const {v8,sha256,platforms}=JSON.parse(readFileSync(join(dir,'sessions.json')));
  assert.equal(v8,'7b50b62cb18f28617959e8452e2cd18195b38bcf');
  assert.equal(Object.keys(sha256).length,files);
  for(const value of Object.values(sha256))assert.match(value,/^[0-9a-f]{64}$/);
  assert.equal(sha256['spec/internal/evidence/'+base+'/chrome.json'],digest(raw));
  const fixture='examples/bootstrap/'+name+'.fixture.mjs';
  const main='packages/cli/scripts/element-types/'+(kind==='element'?'session':kind)+'.mjs';
  const sources=[fixture,main];
  if(hasHandlers){
    sources.push('spikes/js-compat/listener-checks.inc','packages/cli/scripts/element-types/capture-handlers.mjs');
    checkBinaries(JSON.parse(readFileSync(join(dir,'binaries.json'))),sha256);
  }
  for(const path of sources){
    assert.equal(sha256[path],digest(readFileSync(new URL('../../../../'+path,import.meta.url))),path);
  }
  const order=hasHandlers?[kind,...extra,kind]:[kind,kind,...extra];
  const bundles=order.map(s=>s+'.js');
  assert.deepEqual(platforms,environments.map(([platform,system],i)=>{
    const exe=platform+'-session';
    for(const path of [exe,platform+'.gn',...bundles])assert.ok(Object.hasOwn(sha256,path),path);
    const runs=bundles.map(bundle=>({
      argv:[exe,'--browser-apis',bundle],exit:0,stdout:'browser_apis=matched\n',
    }));
    if(hasHandlers)runs.push(listenerRun(platform,platforms[i].runs[runs.length]));
    return {system,runs};
  }));
  const log=readFileSync(join(dir,'node.log'),'utf8');
  const summary=log.split('\n').filter(line=>/^ℹ (tests|pass|fail) /.test(line));
  assert.deepEqual(summary,tests.flatMap(([total,fail])=>[
    'ℹ tests '+total,'ℹ pass '+(total-fail),'ℹ fail '+fail]));
}
assert.equal(process.argv.length,4);
verify(process.argv[2],process.argv[3]);
