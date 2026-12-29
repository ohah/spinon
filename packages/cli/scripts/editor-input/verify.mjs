// 문서 전파와 실제로 교체한 문자, 조합 범위, 실행 파일과 화면을 독립적으로 비교한다.
import assert from 'node:assert/strict';
import {sources} from './source.mjs';
import {editorSteps} from './steps.mjs';
import {inputEvidence} from './evidence.mjs';

const {read,build,capture,bundles,complete}=inputEvidence(sources,import.meta.url,'event');
const programs=new Set();
const edits=[
  ['1','1_1-1','0-1'],
  ['2','2_1-1','0-0'],
  ['A💙B','32_1-1','0-1'],
  ['A💙B4','A💙B4_5-5','1-3'],
  ['A5B4','A5B4_2-2','2-2'],
];
function ordinary(framework,bundler,platform,prefix=''){
  const key=prefix+[framework,bundler,platform].join('-');
  const host=build(key,framework,bundler,platform);
  const web=platform==='web',old=prefix==='before-';
  if(!web&&!prefix)programs.add(host);
  const first=old?'Missing 0':'Checked '+Number(web&&framework!=='react');
  capture(key+'/0',platform,['Editor','Code','Log 0 '+first,'State -'],'',false);
  for(let n=1;n<=6;n++){
    let [value,input,request]=edits[Math.min(n,5)-1];
    let log='Log '+n+' '+(n===5?'CTAF':'CTABF')+' '+n+' '+input+' '+request;
    if(old){
      const raw=['1','12','123','A💙B4','A💙B45','A💙B456'][n-1];
      value=n===3?'A💙B':raw;
      log='Log '+n+' M '+n+' '+raw+'_x -';
    }else if(n===6){
      log=prefix?'Log 7 CTMBF 6 A5B4_x -':'Log 6 CTF 5 - -';
    }
    const field=web&&framework==='svelte'&&n===6?'A56B4':value;
    capture(key+'/'+n,platform,['Editor','Code',log,'State '+value],field,true);
  }
  return host;
}

const ordinaryDex=new Set();
for(const framework of ['react','vue','svelte'])for(const bundler of ['vite','rspack']){
  for(const platform of ['web','android','ios']){
    const code=ordinary(framework,bundler,platform);
    if(platform==='android')ordinaryDex.add(code);
  }
}
assert.equal(ordinaryDex.size,1);
assert.equal(programs.size,7);
for(const platform of ['android','ios'])ordinary('react','vite',platform,'before-');
assert.notEqual(bundles.get('beforereact-vite')[0].sha256,bundles.get('app-react-vite')[0].sha256);
const duplicate=ordinary('vue','vite','android','duplicate-');
const diagnostic=ordinary('vue','vite','android','diagnostic-');
assert.equal(new Set([...ordinaryDex,duplicate,diagnostic]).size,3);
const notes=read('composing-logcat.txt').toString();
assert.match(notes,/after A56B4 same=false.*syncing=false[\s\S]*after A5B4 same=false.*syncing=true[\s\S]*after A5B4 same=true.*composing=0 syncing=false[\s\S]*BaseInputConnection\.setComposingText\(/);

function editor(platform,old=false){
  const android=platform==='android',key=(old?'duplicate-':'')+'editor-'+platform;
  const code=build(key,'react','vite',platform);
  assert.ok(!ordinaryDex.has(code));
  const end=android?'녕':'한';
  let value='',flags='',revision=1,position=0;
  for(const {step,insert} of editorSteps(platform)){
    const composing=['mark','same','other'].includes(step);
    if(insert&&(step!=='same'||old)){
      flags+=Number(composing);
      revision++;
      value=({range:'0',replace:'한',insert:'한2',tail:'한2끝',
        mark:'한2끝한',same:'한2끝한',other:'한2끝녕',echo:'한Q끝'+end})[step];
      position=step==='echo'?2:value.length;
    }
    const tick=step==='refresh'||step==='repeat';
    if(tick)revision++;
    const [anchor,caret]=({range:[0,1],finish:[1,2],move:[2,3],refresh:[2,3],
      repeat:android?[1,0]:[0,1]})[step]??[position,position];
    const focus=!android&&!tick;
    const labels=['Selection','Code','State '+flags.length+' '+value+' '+Number(tick),
      'Input '+position+'-'+position+' '+flags,'Tick','Repeat'];
    const row=capture(key+'/'+step,platform,labels,value,focus);
    const expected={original:true,ready:true,app:value,value,step,revision,anchor,caret,focus,
      action:0,type:android?1:0,start:composing?3:-1,end:composing?4:-1};
    assert.deepEqual(row.field,expected,key+'/'+step);
    assert.deepEqual(row.sample,expected,key+'/'+step+'/first');
  }
  return code;
}

assert.notEqual(editor('android',true),editor('android'));
editor('ios');
const screens=complete(19,188);
console.log('한 줄 입력 전파 · 일반 앱 18개, 변경 전과 진단 4개, 편집기 3개, 화면 '+screens+'개 확인');
