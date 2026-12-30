// 비교 대상 앱에서 사용하는 기준과 별도로, 소유 관계와 규칙 교체의 관찰값을 고정한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {join} from 'node:path';

const dir=process.argv[2];
const load=(...parts)=>readFileSync(join(dir,...parts));
const json=(...parts)=>JSON.parse(load(...parts));
const old='before/vite';
const checks=[
  ["목록 제공",true],
  ["목록",true,true,"[object StyleSheetList]",true,true,true],
  ["번호",null,null,true,true,true,true],
  ["서술자",false,true,true,true],
  ["타입",true,true,true,true,true],
  ["소유",true,null,null,"text/css",null,null,false],
  ["규칙 목록",true,true,true,true,true,null,true],
  ["선택자",true,true,1,true,null,"#box"],
  ["인수","TypeError","TypeError","TypeError","TypeError","TypeError"],
  ["분리",true,null,true,null,true],
  ["철자",true,false],
  ["변경","96px",true,true,true,true,true],
  ["복원","128px",true,true,true,true,true],
];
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
    const expected=!n?'대기':platform==='web'?'일치 13 · '+n+'회':'실패 Error styleSheets 누락';
    const status=rows.filter(r=>/^(대기|일치|실패)/.test(r.label));
    assert.deepEqual(status.map(r=>r.label),[expected]);
    const buttons=rows.filter(r=>r.tag==='button'||r.role?.endsWith('Button'));
    assert.equal(buttons.length,1);
    const [button]=buttons;
    assert.ok(button.enabled&&button.label==='검사'&&button.frame.width>0&&button.frame.height>0);
    assert.equal(load(old,prefix+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  }
}

const rows=[
  ["목록 제공",true],
  ["분리",1,false,true,true,true],
  ["연결",2,true,false,true,true],
  ["표기","p { width: 20px; color: red; }","#a, b { height: 8px; }","p","#a, b",1,1],
  ["규칙",true,true,true,true,null,true,true,1,2,null,true],
  ["순서",["0","1"],["STYLE","STYLE"],true,null,null,true],
  ["제목",true,"두 번째","두 번째","screen",true],
  ["무관한 변경",true,true,true],
  ["같은 원문",true,null,"두 번째",true,true,true,"p { width: 20px; color: red; }",true],
  ["같은 데이터",true,null],
  ["데이터 변경",null,2,1,"p { height: 17px; }"],
  ["데이터 블록",1,false,true,true,true],
  ["예전 규칙",null,"p { height: 17px; }"],
  ["다시 적용",2,true,false,true,true],
  ["같은 타입",true,null,"TEXT/CSS"],
  ["앞으로",null,true,true,true],
  ["뒤로",null,true,true],
  ["중간 조회 없이 재연결",null,true,"p { height: 17px; }"],
  ["조상 분리",1,false,true,true,true],
  ["조상 재연결",true,null,true],
  ["복제 전",true,null,"p{height:17px}"],
  ["복제 후",3,true,true,"p { height: 17px; }"],
  ["복제본 분리",null,"p { height: 17px; }",null],
  ["빈 시트",null,0,2],
  ["미디어",2,".a",4,4,true],
  ["정리",true,1,true,null],
];
const html='<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>p { width: 17px }</style></head><body><div id="box"></div></body></html>';
const source=readFileSync(new URL('lifecycle.js',import.meta.url),'utf8');
const code='(()=>{'+source+'\nconst observed=compareSheets(),expected='+JSON.stringify(rows)+';'+
  'if(JSON.stringify(observed)!==JSON.stringify(expected)){'+
  'const i=expected.findIndex((r,i)=>JSON.stringify(observed[i])!==JSON.stringify(r));'+
  'throw Error("행 "+i+" "+JSON.stringify(observed[i]));}})()';
const hash=data=>createHash('sha256').update(data).digest('hex');
const before=json('native-before.json');
const after=json('native.json');
for(const data of [before,after]){
  assert.equal(data.browser,json('vite','chrome.json').browser);
  assert.equal(data.html,html);
  assert.deepEqual(data.rows,rows);
  assert.equal(data.source,hash(source));
  assert.equal(data.input,hash(code));
  for(const [platform,version] of [['android','17'],['ios','26.2']]){
    assert.equal(data[platform].version,version);
    assert.match(data[platform].host,/^[a-f0-9]{64}$/);
    assert.notEqual(before[platform].host,after[platform].host);
    assert.equal(data[platform].log,data===before?'행 0 ["목록 제공",false]':'검사 통과 1\n검사 통과 2');
  }
}
console.log('스타일시트 목록 앱 13행 및 변경 전 화면 9개, 문서 수명 26행과 플랫폼별 실행 기록 확인');
