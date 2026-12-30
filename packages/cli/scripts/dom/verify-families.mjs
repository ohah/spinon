// 계산값과 선언, 비교 기준과 변경 전후에 설치한 앱의 입력을 각각 대조한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';

const dir=process.argv[2];
const load=(...parts)=>readFileSync(join(dir,...parts));
const json=(...parts)=>JSON.parse(load(...parts));
const old='before/vite';
const shared='Arial, "Times New Roman", 한글, sans-serif';
const next='"A,B", "serif", "다른 글꼴", Emoji😀, monospace';
const denied='NoModificationAllowedError';
const prop='font-family';
const checks=[];
for(const [stage,value] of [['처음',shared],['변경',next],['복원',shared]]){
  const row=(name,...values)=>checks.push([stage+' '+name,...values]);
  row('계산',value,value,value);
  row('대문자',value,'');
  row('우선순위','','','');
  row('이름',prop,'font-size','font-style','font-weight');
  row('번호',true,prop,prop,true);
  row('부모',shared);
  row('숨김','"system-ui", "123", serif');
  row('긴 이름',2075,true,'0px',0);
  row('쓰기',denied,denied,value);
}
checks.push(['분리','','','']);
function declaration(key,value,priority='',suffix=''){
  const css='font-family: '+value+(priority?' !important':'')+';'+suffix;
  checks.push([key,value,value,value,priority,css,suffix?2:1,prop]);
}
declaration('이름 목록','Arial, "Times New Roman", sans-serif');
declaration('인용','"A,B", "two  spaces", 한글, "serif", serif');
const escaped='"a\\"b", "c\\\\d", "123", foo-bar, system-ui';
declaration('이스케이프',escaped,'important');
declaration('오류 뒤 유지',escaped,'important');
checks.push(['제거',escaped,'','',0]);
declaration('전체 선언','"Courier New", Georgia, monospace','',' color: red;');
checks.push(['초기화','','','','','color: red;',1,'color']);

const payload=json('payload.json');
for(const key of [old,'vite','rspack']){
  for(const file of ['chrome.json','chrome-2.625.json','chrome-3.json']){
    const data=json(key,file);
    assert.deepEqual(data.checks,checks);
    assert.deepEqual(data,json('vite',file));
  }
  for(const platform of ['android','ios']){
    const build=json(key,platform+'-build.json');
    const data=payload[key][platform];
    assert.match(data.host,/^[a-f0-9]{64}$/);
    if(platform==='android'){
      assert.match(data.dex,/^[a-f0-9]{64}$/);
      assert.equal(data.dex,payload.vite.android.dex);
    }
    for(const name of ['app.js','shell.html']){
      assert.equal(data[name],build.files.find(f=>f.name===name).sha256);
    }
  }
}
for(const platform of ['android','ios','web']){
  const before=json(old,platform+'-build.json');
  const after=json('vite',platform+'-build.json');
  if(platform!=='web'){
    assert.notEqual(payload[old][platform].host,payload.vite[platform].host);
    assert.match(before.device.app,/^dev\.spinon\.preview\.p[0-9a-f]{16}$/);
    assert.notEqual(before.device.app,after.device.app);
    delete before.device.app;
    delete after.device.app;
  }
  assert.deepEqual(before,after);
  for(const n of [0,1,2]){
    const prefix=platform+'-'+(n?'run'+n:'initial');
    const rows=json(old,prefix+'.json');
    const expected=!n?'대기':platform==='web'?'일치 35 · '+n+'회':'실패 Error 0 ["처음 계산","",null,null]';
    const status=rows.filter(r=>/^(대기|일치|실패)/.test(r.label));
    assert.deepEqual(status.map(r=>r.label),[expected]);
    const buttons=rows.filter(r=>r.tag==='button'||r.role?.endsWith('Button'));
    assert.equal(buttons.length,1);
    const [button]=buttons;
    assert.ok(button.enabled&&button.label==='검사'&&button.frame.width>0&&button.frame.height>0);
    assert.equal(load(old,prefix+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  }
}
console.log('글꼴 목록 35행, 앱 입력과 모바일 패키지 기록, 변경 전 화면 9개 확인');
