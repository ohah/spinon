// 비교 앱에서 실행한 입력과 수집한 전후 화면을 함께 확인한다.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';

const dir=process.argv[2];
const load=(...parts)=>readFileSync(join(dir,...parts));
const json=(...parts)=>JSON.parse(load(...parts));
const old='before/vite';
const chrome=json('vite','chrome.json');
const results=Object.fromEntries(chrome.checks.map(([key,...values])=>[key,values]));
const ok=['ok','값',true,true,true,'x',1];
const invalid='InvalidCharacterError';
const rejected=[invalid,null,false,true,invalid,invalid,1];
const forbidden=new Set([0,9,10,12,13,32,47,61,62]);
assert.deepEqual(results['한글 이름'],['항목']);
assert.deepEqual(results['ASCII 문자별 동작'],[Array.from({length:128},(_,i)=>forbidden.has(i)?rejected:ok)]);
assert.deepEqual(results['여러 글자의 금지 문자'],[Array(9).fill(rejected)]);
assert.deepEqual(results['빈 이름'],[[invalid,null,false,true,invalid,'x',1]]);
assert.deepEqual(results['유니코드'],[Array(8).fill(ok)]);
assert.deepEqual(results['HTML 공백 이외'],[Array(11).fill(ok)]);
assert.deepEqual(results['잘못된 이름과 변환 순서'],[invalid,['이름','값']]);
assert.deepEqual(results['잘못된 이름과 값 예외'],['RangeError','TypeError','TypeError',['이름','값']]);
assert.deepEqual(results['정확한 이름공간 조회'],[null,'@Click','A\u00a0가','a\u000bb']);
assert.deepEqual(results['이름 길이'],['경계',false,false]);

const payload=json('payload.json');
for(const key of [old,'vite','rspack']){
  assert.deepEqual(json(key,'chrome.json'),chrome);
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
    // 검사용 패키지에는 매번 임시 식별자를 부여한다.
    assert.match(before.device.app,/^dev\.spinon\.preview\.p[0-9a-f]{16}$/);
    assert.notEqual(before.device.app,after.device.app);
    delete before.device.app;
    delete after.device.app;
  }
  assert.deepEqual(before,after);
  for(const n of [0,1,2]){
    const prefix=platform+'-'+(n?'run'+n:'initial');
    const rows=json(old,prefix+'.json');
    const expected=!n?'대기':platform==='web'?'일치 32 · '+n+'회':'실패 Error 한글 이름 InvalidCharacterError';
    const status=rows.filter(r=>/^(대기|일치|실패)/.test(r.label));
    assert.deepEqual(status.map(r=>r.label),[expected]);
    const buttons=rows.filter(r=>r.tag==='button'||r.role?.endsWith('Button'));
    assert.equal(buttons.length,1);
    const [button]=buttons;
    assert.ok(button.enabled&&button.label==='검사'&&button.frame.width>0&&button.frame.height>0);
    assert.equal(load(old,prefix+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  }
}
console.log('속성 이름 ASCII 128개, 앱 입력과 모바일 패키지 기록, 변경 전 화면 9개 확인');
