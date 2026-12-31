import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {test} from 'node:test';
import {constants,cpSync,readFileSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {dirname,join} from 'node:path';
import {execFileSync,spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {fingerprint,catalog} from './catalog.mjs';
import pinned from './records.json' with {type:'json'};
import {attributeCases,cases,clipCases,collectionCases,containerCases,deliveryCases,observerCases,optionCases,originalCases,styleCases} from './dom-inputs.mjs';
import {parse, verifyCase} from './dom.mjs';

const expectedCssomChecks=68;
const root=fileURLToPath(new URL('../../',import.meta.url));
function workspace(t){
  const dir=mkdtempSync(join(tmpdir(),'spinon-conformance-'));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  return dir;
}
function check(cwd,...flags){
  const proc=spawnSync(process.execPath,['tools/conformance/check.mjs','--json',...flags],
    {cwd,encoding:'utf8',timeout:240000});
  assert.ifError(proc.error);
  assert.equal(proc.stderr,'');
  return {code:proc.status,...JSON.parse(proc.stdout)};
}

test('경로, 같은 길이의 훼손, 빈 폴더, 링크를 구별하고 설명은 제외한다',t=>{
  const dir=workspace(t);
  writeFileSync(join(dir,'README.md'),'설명');
  assert.throws(()=>fingerprint(dir));
  const a=join(dir,'record');
  writeFileSync(a,'A');
  const original=fingerprint(dir);
  writeFileSync(join(dir,'README.md'),'설명 수정');
  assert.deepEqual(fingerprint(dir),original);
  writeFileSync(a,'B');
  assert.notDeepEqual(fingerprint(dir),original);
  rmSync(a);
  writeFileSync(join(dir,'other'),'A');
  assert.notDeepEqual(fingerprint(dir),original);
  symlinkSync('other',a);
  assert.throws(()=>fingerprint(dir));
});

test('잘못된 옵션은 검사 전에 거부한다',()=>{
  assert.equal(check(root,'--unknown').code,1);
  assert.equal(check(root,'--strict','--strict').code,1);
});

test('보존 결과가 같아도 엄격 판정은 기본 글꼴 차이와 터치 부분 판정을 반환한다',()=>{
  const saved=check(root);
  assert.equal(saved.code,0,JSON.stringify(saved.rows?.filter(row=>row.error)??saved.error));
  assert.equal(saved.reproduced,true);
  assert.equal(saved.conformant,false);
  assert.deepEqual(saved.counts,{pass:31,fail:2,partial:3,blocked:5,na:1});
  assert.deepEqual(saved.rows.map(r=>r.id),catalog.map(r=>r.id));
  const strict=check(root,'--strict');
  assert.equal(strict.code,2,JSON.stringify(strict.rows?.filter(row=>row.error)??strict.error));
  assert.deepEqual(strict.rows,saved.rows);
  const spec=readFileSync(join(root,'spec/0009-conformance-scenarios.md'),'utf8');
  const current=spec.match(/현재 \[엄격 결과\]\((internal\/evidence\/[a-z0-9-]+)\/strict\.json\)/);
  assert.ok(current);
  for(const {code,...actual} of [saved,strict]){
    const report=JSON.parse(readFileSync(join(root,'spec',current[1],actual.strict?'strict.json':'replay.json')));
    assert.deepEqual(actual,report);
  }
  const input=strict.rows.find(r=>r.id==='SC-INPUT-001');
  assert.equal(input.paths.length,16);
  assert.equal(input.files,1383);
  assert.equal(input.checks,22);
  const order=strict.rows.find(r=>r.id==='SC-ASYNC-001');
  assert.equal(order.paths.length,10);
  assert.equal(order.files,1080);
  assert.equal(order.checks,11);
  assert.deepEqual(input.results,{web:'partial',android:'partial',ios:'partial'});
  const names=strict.rows.find(r=>r.id==='SC-A11Y-001');
  assert.equal(names.paths.length,3);
  assert.equal(names.checks,5);
  assert.deepEqual(names.results,{web:'pass',android:'pass',ios:'pass'});
  const keys=strict.rows.find(r=>r.id==='SC-KEYBOARD-001');
  assert.equal(keys.paths.length,25);
  assert.equal(keys.files,4396);
  assert.equal(keys.checks,20);
  assert.deepEqual(keys.results,{web:'pass',android:'pass',ios:'pass'});
  const dom=strict.rows.find(r=>r.id==='SC-DOM-001');
  assert.equal(dom.paths.length,13);
  assert.equal(dom.files,1216);
  assert.equal(dom.checks,25);
  assert.deepEqual(dom.results,{web:'pass',android:'pass',ios:'pass'});
  const query=strict.rows.find(r=>r.id==='SC-QUERY-001');
  assert.equal(query.checks,11);
  assert.equal(query.paths.length,8);
  const html=strict.rows.find(r=>r.id==='SC-HTML-001');
  assert.deepEqual([html.paths.length,html.files,html.checks],[7,557,15]);
  const events=strict.rows.find(r=>r.id==='SC-EVENT-001');
  assert.deepEqual([events.paths.length,events.files,events.checks],[5,155,5]);
  const styles=strict.rows.find(r=>r.id==='SC-CSSOM-001');
  assert.equal(styles.paths.length,23);
  assert.equal(styles.files,3149);
  assert.equal(styles.checks,expectedCssomChecks);
  const life=strict.rows.find(r=>r.id==='SC-LIFE-001');
  assert.deepEqual([life.paths.length,life.files,life.checks],[2,113,3]);
  assert.deepEqual(life.results,{web:'na',android:'blocked',ios:'blocked'});
  assert.equal(strict.rows.length,14);
  assert.equal(strict.rows.flatMap(r=>r.paths).length,122);
  assert.equal(strict.rows.reduce((n,r)=>n+r.files,0),13394);
  assert.equal(strict.rows.reduce((n,r)=>n+r.checks,0),196);
});

test('HTML·클릭 세션의 실행 순서와 로그, 입력과 일치하지 않는 Chrome 기준을 거부한다',t=>{
  const script='packages/cli/scripts/element-types/verify.mjs';
  const work=workspace(t);
  const kinds=['element','attributes','address','relations','click','handlers'];
  for(const kind of kinds){
    const scenario=['click','handlers'].includes(kind)?'SC-EVENT-001':'SC-HTML-001';
    const row=catalog.find(r=>r.id===scenario);
    const match=row.commands.filter(([file,k])=>file===script&&k===kind);
    assert.equal(match.length,1,kind);
    const [,,record]=match[0];
    assert.ok(row.paths.includes(record));
    const dir=join(work,kind);
    cpSync(join(root,record),dir,{recursive:true});
    const read=name=>readFileSync(join(dir,name),'utf8');
    const chrome=read('chrome.json'),sessions=read('sessions.json'),log=read('node.log');
    function check(expected){
      const run=spawnSync(process.execPath,[script,kind,dir],{cwd:root,encoding:'utf8',timeout:10000});
      assert.ifError(run.error);
      assert.equal(run.status,expected,kind+' '+run.stderr.slice(-320));
    }
    check(0);
    if(kind==='handlers'){
      const original=read('binaries.json');
      for(const change of [
        rows=>{rows[0].symbols.CheckListeners=true;},rows=>{rows[1].strings['handler_cycles=24']=false;},
        rows=>{rows[3].tableBytes=0;},rows=>{rows[2].bytes=-1;},rows=>rows.pop(),
      ]){
        const rows=JSON.parse(original);
        change(rows);
        writeFileSync(join(dir,'binaries.json'),JSON.stringify(rows));
        check(1);
      }
      writeFileSync(join(dir,'binaries.json'),original);
    }
    function rewrite(change,expected=1){
      const data=JSON.parse(chrome),history=JSON.parse(sessions);
      change(data,history);
      const bytes=JSON.stringify(data);
      // 연결된 기준 파일과 해시를 동시에 바꾼 경우도 폴더 지문과 별개로 검사한다.
      history.sha256[record+'/chrome.json']=createHash('sha256').update(bytes).digest('hex');
      writeFileSync(join(dir,'chrome.json'),bytes);
      writeFileSync(join(dir,'sessions.json'),JSON.stringify(history));
      check(expected);
    }
    rewrite(()=>{},0);
    const reject=change=>rewrite(change);
    reject((_,s)=>s.platforms[0].runs.pop());
    reject((_,s)=>{s.platforms[1].runs[0].argv[2]='input.js';});
    const changes={
      element:[d=>{d.rows[3].nodes[2][5]='1000000000';},d=>{d.rows[0].other[1]=true;}],
      attributes:[d=>{d.cases[3][3]=false;},d=>{d.copies[0][1]=false;}],
      address:[d=>{d.addresses[8][3]=d.addresses[8][2];},d=>{d.changes[0][7]='https://example.org';}],
      relations:[d=>{d.supported[0][1]=false;},d=>{d.mutations[2][9].push('opener');},d=>{d.text[6][2]='';}],
      handlers:[
        d=>{d.fields[1][1]=d.fields[0][1];},d=>{d.fields.at(-1)[10]=false;},
        d=>{d.fields.at(-2).at(-1)[0][3]='webkittransitionend';},d=>{d.fields[2][8]=false;},
        d=>{d.fields[0][13][0][6]=true;},d=>{d.receivers[0][2]=true;},d=>d.values[0][3].push('객체'),
        d=>d.order.reverse(),d=>d.changes.at(-1)[1].reverse(),d=>d.clicks.pop(),
        d=>{d.cancelled[1][0][0]=true;},d=>d.nested.reverse(),
        (_,s)=>s.platforms[0].runs.reverse(),(_,s)=>{s.platforms[1].runs[4].exit=1;},
        (_,s)=>{s.platforms[0].runs[4].argv[0]='ios-session';},
        (_,s)=>{s.platforms[1].runs[4].stdout=s.platforms[1].runs[4].stdout.replace('cleared=1','cleared=0');},
        (_,s)=>{s.sha256['android-gc']=s.sha256['android-session'];},
        (_,s)=>{s.sha256['ios-gc']=s.sha256['android-gc'];},
        (_,s)=>{s.sha256['spikes/js-compat/listener-checks.inc']='0'.repeat(64);},
      ],
      click:[
        d=>{d.events[0][6]=true;},d=>{d.elements[1][3]=2;},d=>{d.groups[4][2]=1;},
        d=>d.recursion.reverse(),d=>d.propagation[4][1].pop(),
        (_,s)=>{s.platforms[1]=s.platforms[0];},(_,s)=>{s.platforms[0].runs[0].exit=1;},
        (_,s)=>{s.platforms[1].runs[1].stdout+='browser_apis=matched\n';},
        (_,s)=>{s.sha256['examples/bootstrap/script-click.fixture.mjs']='0'.repeat(64);},
        (_,s)=>{delete s.sha256['click.js'];},(_,s)=>{s.v8='0'.repeat(40);},
      ],
    };
    for(const change of changes[kind])reject(change);
    writeFileSync(join(dir,'chrome.json'),chrome);
    writeFileSync(join(dir,'sessions.json'),sessions);
    writeFileSync(join(dir,'node.log'),log.replace(/^ℹ fail [1-9]\d*$/m,'ℹ fail 0'));
    check(1);
  }
});

for(const [name,source,script,record] of [
  ['빈 문서','s08-ui-2026-12-28/empty','check-mixed.mjs','result.json'],
  ['버튼','s08-button-taps-2026-12-29','guard/document.mjs','inputs.json'],
]){
  test('수집기 보관본의 경로 변경과 원문 훼손을 구분한다 · '+name,t=>{
    const dir=workspace(t);
    const file=join(dir,record);
    const verifier=join(root,'packages/cli/scripts',script);
    cpSync(join(root,'spec/internal/evidence',source),dir,{recursive:true});
    function checkCopy(ok){
      const run=spawnSync(process.execPath,[verifier,dir,'--verify'],{cwd:root,encoding:'utf8',timeout:60000});
      assert.ifError(run.error);
      assert.equal(run.status,ok?0:1,run.stderr);
      if(!ok)assert.match(run.stderr,/AssertionError/);
    }
    checkCopy(true);
    const original=readFileSync(file,'utf8');
    // JSON으로 읽으면 동일해도 이전 수집기 지문을 적용하는 대상은 원문뿐이다.
    const changed=original.replace('\n',' ');
    assert.notEqual(changed,original);
    assert.deepEqual(JSON.parse(changed),JSON.parse(original));
    writeFileSync(file,changed);
    checkCopy(false);
    if(script==='check-mixed.mjs'){
      const current=JSON.parse(original);
      current.oracle=createHash('sha256').update(readFileSync(verifier)).digest('hex');
      writeFileSync(file,JSON.stringify(current));
      checkCopy(true);
      current.trees[0][1]='0'.repeat(64);
      writeFileSync(file,JSON.stringify(current));
      checkCopy(false);
    }
  });
}

test('빠진 자료와 실패한 검사기는 판정을 지우고 독립된 검사는 계속한다',t=>{
  const dir=workspace(t);
  // 4388206a7에서 약 256 MiB의 입력을 복사하다 두 번 ENOSPC가 났다.
  // macOS의 Node 24.20.0은 복제 옵션으로도 별도 공간을 써서 시스템 복사를 사용한다.
  // 사본을 바꿔도 원본 기록과 기존 일곱 실패 판정이 유지돼야 한다.
  const copy=file=>{
    const source=join(root,file),target=join(dir,file);
    mkdirSync(dirname(target),{recursive:true});
    if(process.platform==='darwin')execFileSync('/bin/cp',['-cR',source,target]);
    else cpSync(source,target,{recursive:true,mode:constants.COPYFILE_FICLONE});
  };
  copy('tools/conformance');
  // 시트 비교기는 문서 수명과 편집 입력의 해시도 대조한다. 입력과 검사기를 함께 복사한다.
  copy('tools/css-reference/cssom-sheets');
  copy('spec/0009-conformance-scenarios.md');
  for(const item of catalog.flatMap(s=>s.paths))copy(item);
  const missing=join(dir,catalog[1].paths[0],'web/1.png');
  rmSync(missing);
  const last=id=>join(dir,catalog.find(r=>r.id===id).paths.at(-1));
  const taps=catalog.find(r=>r.id==='SC-INPUT-001').paths.find(path=>path.endsWith('/c20-tap-state-2026-12-30'));
  rmSync(join(dir,taps,'react-vite-web/drag.json'));
  const index=join(last('SC-A11Y-001'),'index.json');
  const raw=readFileSync(index);
  raw[0]^=1;
  writeFileSync(index,raw);
  const keyboard=catalog.find(r=>r.id==='SC-KEYBOARD-001');
  const key=join(dir,keyboard.paths[2],'after/rspack/1.png');
  const image=readFileSync(key);
  image[image.length-1]^=1;
  writeFileSync(key,image);
  rmSync(join(last('SC-DOM-001'),'before/vite/ios-run1.json'));
  rmSync(join(last('SC-QUERY-001'),'descendants/vite/chrome.json'));
  // 실제 CLI 검사기는 원본 경로에서 읽되, 임시 경로에 표면 검사기를 넣지 않아 실행 실패를 유도한다.
  symlinkSync(join(root,'packages'),join(dir,'packages'),'dir');
  const result=check(dir,'--strict');
  for(const item of catalog.flatMap(s=>s.paths)){
    assert.deepEqual(fingerprint(join(root,item)),pinned[item],item);
  }
  assert.equal(result.code,1);
  assert.equal(result.reproduced,false);
  assert.equal(result.conformant,null);
  const failed=result.rows.filter(r=>r.error);
  assert.deepEqual(failed.map(x=>x.id),['SC-CSS-001','SC-INPUT-001','SC-LIFE-001','SC-A11Y-001','SC-KEYBOARD-001','SC-DOM-001','SC-QUERY-001']);
  assert.equal(failed[0].error,'기록 수 또는 해시 불일치');
  assert.equal(failed[1].error,'기록 수 또는 해시 불일치');
  assert.equal(failed[2].error,'검사기 실패');
  for(const row of failed.slice(3))assert.equal(row.error,'기록 수 또는 해시 불일치');
  const sheets=result.rows.find(r=>r.id==='SC-CSSOM-001');
  assert.equal(sheets.checks,expectedCssomChecks);
  assert.deepEqual(sheets.results,{web:'pass',android:'pass',ios:'pass'});
  assert.equal(result.rows.at(-1).id,'SC-OBSERVE-001');
  assert.ok(failed.every(x=>!x.results));
  assert.equal(result.rows.at(-1).checks,7);
  assert.deepEqual(result.rows.at(-1).results,{web:'pass',android:'pass',ios:'pass'});
});

test('입력의 순서와 실제 선택, 조합 범위, 제출 번호와 앱 원문을 각각 대조한다',t=>{
  const item=catalog.find(row=>row.id==='SC-KEYBOARD-001');
  const [script,path]=item.commands.find(([file])=>file.endsWith('selection/verify.mjs'));
  assert.equal(path,'spec/internal/evidence/u06-selection-2026-12-29');
  const dir=workspace(t);
  cpSync(join(root,path),dir,{recursive:true});
  const expected=fingerprint(dir);
  assert.equal(expected.files,502);
  function run(status,flags=['--recorded']){
    const proc=spawnSync(process.execPath,[join(root,script),dir,...flags],{cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(proc.error);
    assert.equal(proc.status,status,proc.stderr);
    if(status)assert.match(proc.stderr,/ERR_ASSERTION/);
  }
  run(1,[]);
  run(0);
  for(const [relative,change] of [
    ['web/vite/expand',r=>r.field.caret=2],
    ['web/rspack/tick',r=>r.field.anchor=3],
    ['before/android/next',r=>r.field.value='aXXdq'],
    ['before-focus/ios/upper',r=>r.field.caret=2],
    ['after/android/emoji',r=>r.field.anchor=2],
    ['after/ios/echo',r=>r.field.caret=3],
    ['after-focus/android/expand',r=>r.field.focus=false],
    ['after-focus/ios/mark',r=>r.field.start=-1],
    ['rspack/android/tail',r=>r.tree.find(v=>v.label?.startsWith('State ')).label='State 9 a한끝글c a한끝글c 1'],
    ['rspack/ios/finish',r=>r.sample.revision++],
    ['rspack-focus/android/build',r=>r.hashes.source='0'.repeat(64)],
    ['rspack-focus/ios/empty',r=>r.png='0'.repeat(64)],
  ]){
    const f=join(dir,relative+'.json'),original=readFileSync(f);
    const altered=JSON.parse(original);
    change(altered);
    writeFileSync(f,JSON.stringify(altered,null,2)+'\n');
    assert.notDeepEqual(fingerprint(dir),expected);
    try{run(1);}finally{writeFileSync(f,original);}
  }
  assert.deepEqual(fingerprint(dir),expected);
  run(0);
});

test('읽기 전용을 잠그고 풀 때 앱·편집기·실행 파일과 조합 회귀를 각각 확인한다',t=>{
  const row=catalog.find(r=>r.id==='SC-KEYBOARD-001');
  const path='spec/internal/evidence/u06-readonly-2026-12-30';
  assert.ok(row.paths.includes(path));
  const dir=workspace(t);
  cpSync(join(root,path),dir,{recursive:true});
  const original=fingerprint(dir);
  assert.equal(original.files,198);
  const [origin,history]=row.commands.filter(([,dir])=>dir===path||dir===path+'/composition');
  assert.deepEqual(origin,['packages/cli/scripts/readonly/verify.mjs',path]);
  assert.deepEqual(history,['packages/cli/scripts/composition/verify.mjs',path+'/composition','--current']);
  const app=[...origin,'--recorded-readonly'];
  const composition=[history[0],history[1],'--recorded-readonly'];
  function run([script,where,...args],status){
    const result=spawnSync(process.execPath,[join(root,script),dir+where.slice(path.length),...args],
      {cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(result.error);
    assert.equal(result.status,status,result.stderr);
    if(status)assert.match(result.stderr,/ERR_ASSERTION/);
  }
  run(origin,1);
  run(history,1);
  run(app,0);
  run(composition,0);
  for(const [target,relative,change] of [
    [app,'android-vite/result',r=>r.inputs.host='0'.repeat(64)],
    [app,'ios-rspack/result',r=>r.inputs.controls='0'.repeat(64)],
    [app,'editor-ios/build',r=>r.hashes.fixture='0'.repeat(64)],
    [composition,'composition/after/marked/android/build',r=>r.hashes.source='0'.repeat(64)],
    [app,'web-vite/result',r=>r.frames[0].field.locked=false],
    [app,'android-rspack/result',r=>r.frames[3].after.find(x=>x.label==='Code').value='B7373'],
    [app,'ios-vite/result',r=>r.frames[5].after.find(x=>x.label==='Code').value='B73'],
    [app,'editor-android/late',r=>r.field.value+='끝'],
    [app,'editor-ios/attempt',r=>r.sample.cut=true],
    [app,'payload',r=>r['android-rspack'].host=r['android-vite'].host],
    [app,'payload',r=>r['editor-android'].binary=r['android-vite'].binary],
    [app,'payload',r=>r['ios-rspack']['app.js']=r['ios-vite']['app.js']],
    [composition,'composition/after/marked/android/hold',r=>r.sample.start=-1],
    [composition,'composition/after/marked/ios/hold',r=>r.field.value='KHK'],
  ]){
    const file=join(dir,relative+'.json'),bytes=readFileSync(file);
    const data=JSON.parse(bytes);
    change(data);
    writeFileSync(file,JSON.stringify(data,null,2)+'\n');
    assert.notDeepEqual(fingerprint(dir),original);
    try{run(target,1);}finally{writeFileSync(file,bytes);}
  }
  assert.deepEqual(fingerprint(dir),original);
  run(app,0);
  run(composition,0);
});

test('앱에서 지정한 선택과 사용자가 이동한 범위, 조합 종료 뒤 실제 편집을 구분한다',t=>{
  const row=catalog.find(r=>r.id==='SC-KEYBOARD-001');
  const path='spec/internal/evidence/u06-input-range-2026-12-30';
  const script='packages/cli/scripts/input-range/verify.mjs';
  assert.deepEqual(row.commands.filter(([file])=>file===script),[[script,path]]);
  assert.ok(row.paths.includes(path));
  const dir=workspace(t);
  cpSync(join(root,path),dir,{recursive:true});
  const original=fingerprint(dir);
  assert.equal(original.files,225);
  function run(status,flags=['--recorded-range']){
    const result=spawnSync(process.execPath,[join(root,script),dir,...flags],
      {cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(result.error);
    assert.equal(result.status,status,result.stderr);
    if(status)assert.match(result.stderr,/ERR_ASSERTION/);
  }
  run(1,[]);
  run(0);
  const field=r=>r.rows.find(x=>x.label==='Code');
  for(const [relative,change] of [
    ['buttons/web-rspack/ranges',r=>r[5].selected[2]='forward'],
    ['buttons/web-vite/1',r=>r.field[2]=2],
    ['focused/web-vite/2',r=>r.field[1]=2],
    ['before-android/missing',r=>r.rows.find(x=>x.label==='Missing').label='Requested 1 3'],
    ['buttons/ios-vite/middle',r=>r.rows.find(x=>x.label==='Requested 1 3').label='Missing'],
    ['focused/ios-rspack/edit1',r=>field(r).value='a💙7bc'],
    ['focused/android-vite/edit2',r=>field(r).focused=false],
    ['editor-android/mark',r=>r.field.start=-1],
    ['editor-ios/finish',r=>r.field.anchor=4],
    ['editor-ios/finish',r=>r.sample.caret=3],
    ['editor-android/refresh',r=>r.field.caret=0],
    ['editor-android/repeat',r=>r.field.anchor=0],
    ['editor-ios/repeat',r=>r.field.caret=0],
    ['editor-ios/build',r=>r.hashes.source='0'.repeat(64)],
    ['payload',r=>r['focused/android-vite'].editor=r['editor-android'].editor],
    ['payload',r=>r['buttons/ios-vite'].files[0].sha256='0'.repeat(64)],
    ['focused/android-rspack/edit3',r=>r.png='0'.repeat(64)],
  ]){
    const file=join(dir,relative+'.json'),bytes=readFileSync(file);
    const data=JSON.parse(bytes);
    change(data);
    writeFileSync(file,JSON.stringify(data,null,2)+'\n');
    try{
      assert.notDeepEqual(fingerprint(dir),original);
      run(1);
    }finally{writeFileSync(file,bytes);}
  }
  assert.deepEqual(fingerprint(dir),original);
  run(0);
});

test('사용자 커서와 앱 요청, 조합 중 위치, 이전 실행의 실패 기록을 따로 검사한다',t=>{
  const path='spec/internal/evidence/u06-selection-read-2026-12-30';
  const script='packages/cli/scripts/selection-read/verify.mjs';
  const row=catalog.find(item=>item.id==='SC-KEYBOARD-001');
  assert.ok(row.paths.includes(path));
  assert.deepEqual(row.commands.filter(([file])=>file===script),[[script,path]]);
  const dir=workspace(t);
  cpSync(join(root,path),dir,{recursive:true});
  const original=fingerprint(dir);
  assert.equal(original.files,162);
  function run(status){
    const result=spawnSync(process.execPath,[join(root,script),dir],{cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(result.error);
    assert.equal(result.status,status,result.stderr);
    if(status)assert.match(result.stderr,/ERR_ASSERTION/);
  }
  run(0);
  const changeLabel=(prefix,value)=>r=>(r.rows||r.tree).find(x=>x.label?.startsWith(prefix)).label=value;
  for(const [relative,change] of [
    ['chrome',r=>r[4][2]=3],
    ['after-web-vite/bounds',r=>r[16][4]='backward'],
    ['after-web-rspack/key-left',r=>r.selection[2]=2],
    ['before-android-rspack/key-7',changeLabel('Input ','Input 2 2 none')],
    ['before-ios-rspack/key-0',changeLabel('Live ','Live 1 3 none')],
    ['after-android-rspack/key-0',changeLabel('Live ','Live 1 3 none')],
    ['after-ios-vite/key-0',changeLabel('Request ','Request 1 3 none')],
    ['after-android-vite/key-7',changeLabel('Input ','Input 3 3 none')],
    ['after-ios-rspack/key-left',changeLabel('State ','State 3 a7bc')],
    ['after-android-rspack/key-left',changeLabel('Live ','Live 2 2 none')],
    ['after-android-vite/key-2',r=>r.rows.find(x=>x.label==='Code').value='a72bc'],
    ['after-ios-rspack/key-9',r=>r.png='0'.repeat(64)],
    ['editor-android/mark',r=>r.field.end=-1],
    ['editor-ios/finish',r=>[r.field,r.sample]=[r.sample,r.field]],
    ['editor-android/echo',r=>r.field.caret=1],
    ['editor-ios/move',changeLabel('Live ','Live 0 1 none')],
    ['editor-android/refresh',r=>r.field.anchor=1],
    ['editor-ios/repeat',r=>r.field.caret=0],
    ['editor-ios/build',r=>r.hashes.fixture='0'.repeat(64)],
    ['payload',r=>r['after-android-vite'].editor=r['editor-android'].editor],
    ['payload',r=>r['before-ios-rspack'].files[0].sha256='0'.repeat(64)],
  ]){
    const file=join(dir,relative+'.json'),bytes=readFileSync(file);
    const data=JSON.parse(bytes);
    change(data);
    assert.notDeepEqual(data,JSON.parse(bytes));
    writeFileSync(file,JSON.stringify(data,null,2)+'\n');
    try{
      assert.notDeepEqual(fingerprint(dir),original);
      run(1);
    }finally{writeFileSync(file,bytes);}
  }
  assert.deepEqual(fingerprint(dir),original);
  run(0);
});

test('선택 알림의 횟수·순서, 첫 관찰과 안정된 위치, 화면과 빌드를 따로 검사한다',t=>{
  const path='spec/internal/evidence/u06-selection-events-2026-12-30';
  const script='packages/cli/scripts/selection-events/verify.mjs';
  const row=catalog.find(item=>item.id==='SC-KEYBOARD-001');
  assert.ok(row.paths.includes(path));
  assert.deepEqual(row.commands.filter(([file])=>file===script),[[script,path]]);
  const dir=workspace(t);
  cpSync(join(root,path),dir,{recursive:true});
  const original=fingerprint(dir);
  assert.equal(original.files,227);
  function run(status){
    const result=spawnSync(process.execPath,[join(root,script),dir],{cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(result.error);
    assert.equal(result.status,status,result.stderr);
    if(status)assert.match(result.stderr,/ERR_ASSERTION/);
  }
  run(0);
  const label=(prefix,value)=>r=>r.tree.find(x=>x.label?.startsWith(prefix+' ')).label=prefix+' '+value;
  for(const [relative,change] of [
    ['react-vite-web/ready',label('Groups','CS.CS.CSS.CS.CS.SC.CS')],
    ['svelte-rspack-web/left',label('Live','CC 4-4')],
    ['vue-vite-web/focus',label('Other','CS.-.-')],
    ['react-rspack-web/insert',r=>r.snapshot='0'.repeat(64)],
    ['before-react-vite-android/left',label('Live','C 4-4')],
    ['before-react-vite-ios/insert',label('Live','CIC 5-5')],
    ['svelte-vite-android/ready',label('Groups','CS.-.CSCS.CS.CS.CS.CS')],
    ['vue-vite-android/left',label('Live','C 5-5')],
    ['react-rspack-ios/left',label('Live','CS 4-4')],
    ['svelte-rspack-ios/insert',label('Live','CCI 5-5')],
    ['vue-rspack-ios/insert',r=>r.tree.find(n=>n.label==='Code').value='a💙bc1'],
    ['react-vite-android/insert',r=>r.png='0'.repeat(64)],
    ['react-vite-ios/build',r=>r.inputs['trace.js']='0'.repeat(64)],
    ['editor-android/range',r=>r.sample.revision++],
    ['editor-android/same',label('Seen','CSCS 1-3')],
    ['editor-ios/caret',r=>r.field.caret=2],
    ['editor-ios/expand',r=>r.sample.anchor++],
    ['editor-android/replace',r=>r.field.app='aQbc'],
    ['editor-ios/build',r=>r.hashes.driver='0'.repeat(64)],
    ['payload',r=>Object.values(r).find(x=>x.fixture).fixture=false],
    ['payload',r=>Object.values(r).find(x=>!x.fixture).binary='0'.repeat(64)],
  ]){
    const file=join(dir,relative+'.json'),bytes=readFileSync(file);
    const data=JSON.parse(bytes);
    change(data);
    assert.notDeepEqual(data,JSON.parse(bytes));
    writeFileSync(file,JSON.stringify(data,null,2)+'\n');
    try{
      assert.notDeepEqual(fingerprint(dir),original);
      run(1);
    }finally{writeFileSync(file,bytes);}
  }
  assert.deepEqual(fingerprint(dir),original);
  run(0);
});

test('입력 전파와 값 적용, 조합 재지정과 실제 교체의 차이를 검사한다',t=>{
  const path='spec/internal/evidence/j12-editor-input-2026-12-30';
  const script='packages/cli/scripts/editor-input/verify.mjs';
  const row=catalog.find(item=>item.id==='SC-KEYBOARD-001');
  assert.ok(row.paths.includes(path));
  assert.deepEqual(row.commands.filter(([file])=>file===script),[[script,path]]);
  const dir=workspace(t);
  cpSync(join(root,path),dir,{recursive:true});
  const original=fingerprint(dir);
  assert.equal(original.files,445);
  function run(status){
    const result=spawnSync(process.execPath,[join(root,script),dir],{cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(result.error);
    assert.equal(result.status,status,result.stderr);
    if(status)assert.match(result.stderr,/ERR_ASSERTION/);
  }
  run(0);
  const changeLabel=(prefix,value)=>r=>r.tree.find(x=>x.label?.startsWith(prefix)).label=value;
  for(const [relative,change] of [
    ['react-vite-web/1',changeLabel('Log ','Log 1 TCABF 1 1_1-1 0-1')],
    ['vue-rspack-web/0',changeLabel('Log ','Log 0 Checked 0')],
    ['svelte-vite-web/6',r=>r.tree.find(x=>x.label==='Code').value='A5B4'],
    ['svelte-rspack-web/2',r=>r.snapshot='0'.repeat(64)],
    ['before-react-vite-ios/2',changeLabel('State ','State 2')],
    ['before-react-vite-android/1',changeLabel('Log ','Log 1 CTABF 1 1_1-1 0-1')],
    ['react-vite-android/2',r=>r.tree.find(x=>x.label==='Code').value='12'],
    ['vue-rspack-ios/3',changeLabel('Log ','Log 3 CTABF 3 32_1-1 0-0')],
    ['svelte-vite-ios/4',changeLabel('Log ','Log 4 CTABF 4 A💙B4_4-4 1-3')],
    ['react-rspack-android/5',changeLabel('Log ','Log 5 CTABF 5 A5B4_2-2 2-2')],
    ['vue-vite-android/6',changeLabel('Log ','Log 7 CTMBF 6 A5B4_x -')],
    ['duplicate-vue-vite-android/6',changeLabel('Log ','Log 6 CTF 5 - -')],
    ['diagnostic-vue-vite-android/6',r=>r.png='0'.repeat(64)],
    ['duplicate-editor-android/same',changeLabel('State ','State 5 한2끝한 0')],
    ['editor-android/same',r=>r.sample.revision++],
    ['editor-android/other',changeLabel('Input ','Input 4-4 000010')],
    ['editor-ios/mark',r=>r.field.start=-1],
    ['editor-ios/finish',r=>r.field.caret=4],
    ['editor-android/echo',r=>r.field.value='한Q끝한'],
    ['editor-ios/build',r=>r.hashes.fixture='0'.repeat(64)],
    ['payload',r=>Object.values(r).find(x=>x.diagnostic).diagnostic=false],
    ['payload',r=>Object.values(r).find(x=>x.fixture).files[0].sha256='0'.repeat(64)],
  ]){
    const file=join(dir,relative+'.json'),bytes=readFileSync(file);
    const data=JSON.parse(bytes);
    change(data);
    assert.notDeepEqual(data,JSON.parse(bytes));
    writeFileSync(file,JSON.stringify(data,null,2)+'\n');
    try{
      assert.notDeepEqual(fingerprint(dir),original);
      run(1);
    }finally{writeFileSync(file,bytes);}
  }
  assert.deepEqual(fingerprint(dir),original);
  run(0);
});

test('조합 종료의 원문과 편집 횟수가 달라지면 파일 지문과 내용 검사에서 거부한다',t=>{
  const item=catalog.find(row=>row.id==='SC-KEYBOARD-001');
  const record='spec/internal/evidence/u06-composition-end-2026-12-29';
  assert.ok(item.paths.includes(record));
  const [script,path]=item.commands.find(([,p])=>p===record);
  assert.equal(path,record);
  assert.equal(script,'packages/cli/scripts/composition/verify.mjs');
  const dir=workspace(t);
  cpSync(join(root,record),dir,{recursive:true});
  const original=fingerprint(dir);
  assert.equal(original.files,152);
  function run(status){
    const result=spawnSync(process.execPath,[join(root,script),dir,'--recorded'],{cwd:root,encoding:'utf8'});
    assert.equal(result.status,status,result.stderr);
    if(status)assert.match(result.stderr,/ERR_ASSERTION/);
  }
  run(0);
  for(const [platform,version,change] of [
    ['android','before',r=>r.field.value='K'],
    ['ios','before',r=>r.field.revision=3],
    ['android','after',r=>r.field.value='한'],
    ['ios','after',r=>r.tree.find(row=>row.label?.startsWith('State ')).label='State 3 한 K'],
  ]){
    const file=join(dir,version,'marked',platform,'finish.json');
    const data=readFileSync(file),record=JSON.parse(data);
    change(record);
    writeFileSync(file,JSON.stringify(record,null,2)+'\n');
    assert.notDeepEqual(fingerprint(dir),original);
    run(1);
    writeFileSync(file,data);
  }
  assert.deepEqual(fingerprint(dir),original);
  run(0);
});

function verifyInputChanges(t,kind,extra,files){
  assert.ok(catalog.find(row=>row.id==='SC-DOM-001').paths.includes(extra));
  const dir=workspace(t);
  cpSync(join(root,extra),dir,{recursive:true});
  const expected=fingerprint(dir);
  assert.equal(expected.files,files);
  const run=code=>{
    const proc=spawnSync(process.execPath,['packages/cli/scripts/verify-dom.mjs',dir,kind],
      {cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(proc.error);
    assert.equal(proc.status,code,proc.stderr);
    if(code)assert.match(proc.stderr,/AssertionError/);
  };
  run(0);
  for(const file of ['vite/chrome.json','rspack/ios-build.json']){
    const path=join(dir,file);
    const raw=readFileSync(path);
    const data=JSON.parse(raw);
    if(data.checks){
      if(kind==='htmlns')data.checks[0][1][0][1]=3;
      else data.checks[0][2]=2;
    }else data.input=(data.input[0]==='a'?'b':'a')+data.input.slice(1);
    writeFileSync(path,JSON.stringify(data,null,2)+'\n');
    assert.notEqual(fingerprint(dir).sha256,expected.sha256);
    run(1);
    writeFileSync(path,raw);
  }
  assert.deepEqual(fingerprint(dir),expected);
  run(0);
}

test('HTML 이름공간의 Chrome 결과와 각 번들러 입력을 대조한다',t=>{
  verifyInputChanges(t,'htmlns','spec/internal/evidence/j10-create-element-ns-2026-12-29',177);
});

test('일반 요소 생성의 Chrome 결과와 각 번들러 입력을 대조한다',t=>{
  verifyInputChanges(t,'localnames','spec/internal/evidence/j10-element-names-2026-12-29',95);
  const base=join(root,'spec/internal/evidence/j10-element-names-2026-12-29');
  const json=path=>JSON.parse(readFileSync(join(base,path+'.json'),'utf8'));
  assert.deepEqual(json('before/chrome'),json('vite/chrome'));
  const first=json('before/chrome').checks[0];
  assert.deepEqual(first,['서술자','createElement',1,true,true,true]);
  const failed=first.with(4,false);
  assert.ok(json('before/android-run1').some(v=>v.label==='실패 Error 0 '+JSON.stringify(failed)));
  assert.ok(json('vite/android-run1').some(v=>v.label==='일치 21 · 1회'));
});

test('속성 이름의 문자별 비교와 전후 앱에서 잘못된 기록을 검출한다',t=>{
  const item=catalog.find(row=>row.id==='SC-DOM-001');
  const extra='spec/internal/evidence/j10-attribute-names-2026-12-30';
  const dir=workspace(t);
  cpSync(join(root,extra),dir,{recursive:true});
  const expected=fingerprint(dir);
  assert.equal(expected.files,280);
  const script='packages/cli/scripts/dom/verify-attribute-names.mjs';
  assert.ok(item.paths.includes(extra));
  assert.deepEqual(item.commands.filter(([file])=>file===script),[[script,extra]]);
  const run=code=>{
    const result=spawnSync(process.execPath,[script,dir],{cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(result.error);
    assert.equal(result.status,code,result.stderr);
    if(code)assert.match(result.stderr,/AssertionError/);
  };
  run(0);
  for(const [name,change] of [
    ['vite/chrome.json',data=>{data.checks[1][1][61][0]='ok';}],
    ['vite/chrome.json',data=>{data.checks[17][2].reverse();}],
    ['before/vite/ios-run1.json',data=>{data.length=0;}],
    ['before/vite/android-build.json',data=>{data.files[0].bytes++;}],
    ['payload.json',data=>{data['before/vite'].android.dex='0'.repeat(64);}],
    ['payload.json',data=>{data.rspack.ios['app.js']='1'.repeat(64);}],
    ['before/vite/web-run2.png',null],
  ]){
    const file=join(dir,name);
    const raw=readFileSync(file);
    if(change){
      const data=JSON.parse(raw);
      change(data);
      writeFileSync(file,JSON.stringify(data,null,2)+'\n');
    }else writeFileSync(file,raw.subarray(1));
    assert.notEqual(fingerprint(dir).sha256,expected.sha256);
    run(1);
    writeFileSync(file,raw);
  }
  assert.deepEqual(fingerprint(dir),expected);
  run(0);
});

test('DOM의 첫 실패 로그와 수정 후 화면을 함께 보존한다',t=>{
  const item=catalog.find(row=>row.id==='SC-DOM-001');
  const extra='spec/internal/evidence/j10-attribute-namespace-2026-12-29';
  assert.ok(item.paths.includes(extra));
  const dir=workspace(t);
  cpSync(join(root,extra),dir,{recursive:true});
  const expected=fingerprint(dir);
  assert.equal(expected.files,187);
  writeFileSync(join(dir,'README.md'),'설명만 변경');
  assert.deepEqual(fingerprint(dir),expected);
  const shot=join(dir,'rspack/ios-run2.png');
  const data=readFileSync(shot);
  data[data.length-1]^=1;
  writeFileSync(shot,data);
  const changed=fingerprint(dir);
  assert.equal(changed.files,expected.files);
  assert.notEqual(changed.sha256,expected.sha256);
  data[data.length-1]^=1;
  writeFileSync(shot,data);
  assert.deepEqual(fingerprint(dir),expected);
  rmSync(join(dir,'before/v8.log'));
  assert.equal(fingerprint(dir).files,expected.files-1);
});

test('기기 실행과 재검사 인자를 분리하고 입력 순서와 개수를 고정한다',()=>{
  assert.equal(cases.length,41);
  assert.equal(optionCases.length,36);
  assert.equal(optionCases.reduce((n,c)=>n+c.count,0),954);
  assert.equal(parse(['--verify-options','out']).mode,'--verify-options');
  assert.deepEqual(cases.filter(c=>!optionCases.includes(c)).map(c=>c.name),
    ['aria','names','containerline','containerrepeat','containerimplicit']);
  assert.equal(deliveryCases.length,32);
  assert.equal(deliveryCases.reduce((n,c)=>n+c.count,0),856);
  assert.equal(parse(['--verify-delivery','out']).mode,'--verify-delivery');
  assert.deepEqual(optionCases.filter(c=>!deliveryCases.includes(c)).map(c=>c.name),['owners','custom','displays','precision']);
  assert.equal(collectionCases.length,29);
  assert.equal(collectionCases.reduce((n,c)=>n+c.count,0),788);
  assert.equal(parse(['--verify-collections','out']).mode,'--verify-collections');
  assert.deepEqual(deliveryCases.filter(c=>!collectionCases.includes(c)).map(c=>c.name),['containercolumn','containergrid','batches']);
  assert.equal(clipCases.length,27);
  assert.equal(clipCases.reduce((n,c)=>n+c.count,0),731);
  assert.equal(parse(['--verify-clips','out']).mode,'--verify-clips');
  assert.deepEqual(collectionCases.filter(c=>!clipCases.includes(c)).map(c=>c.name),['adjacent','descendants']);
  assert.equal(attributeCases.length,22);
  assert.equal(attributeCases.reduce((n,c)=>n+c.count,0),583);
  assert.equal(parse(['--verify-attributes','out']).mode,'--verify-attributes');
  assert.deepEqual(clipCases.filter(c=>!attributeCases.includes(c)).map(c=>c.name),
    ['containerauto','containerflex','keywords','scrollmargin','scrollclip']);
  assert.equal(observerCases.length,19);
  assert.equal(observerCases.reduce((n,c)=>n+c.count,0),497);
  assert.equal(parse(['--verify-observers','out']).mode,'--verify-observers');
  assert.deepEqual(attributeCases.filter(c=>!observerCases.includes(c)).map(c=>c.name),['attributes','dataset','roots']);
  assert.equal(containerCases.length,14);
  assert.equal(containerCases.reduce((n,c)=>n+c.count,0),371);
  assert.equal(parse(['--verify-containers','out']).mode,'--verify-containers');
  assert.deepEqual(observerCases.filter(c=>!containerCases.includes(c)).map(c=>c.name),
    ['containerbox','containerflow','indices','margins','pixels']);
  assert.equal(styleCases.length,12);
  assert.equal(styleCases.reduce((n,c)=>n+c.count,0),319);
  assert.equal(parse(['--verify-style','out']).mode,'--verify-style');
  assert.deepEqual(containerCases.filter(c=>!styleCases.includes(c)).map(c=>c.name),['children','containers']);
  assert.deepEqual(originalCases.map(c=>c.name),
    ['order','text','editing','collections','tokens','selectors','layout','events','inputs']);
  assert.equal(originalCases.reduce((n,c)=>n+c.count,0),234);
  assert.equal(parse(['--verify-original','out']).mode,'--verify-original');
  assert.equal(new Set(cases.map(c=>c.name)).size,41);
  assert.equal(cases.reduce((n,c)=>n+c.count,0),1082);
  const args=['--run','out','emulator-5554','00000000-0000-0000-0000-000000000000','sock'];
  assert.equal(parse(args).mode,'--run');
  assert.equal(parse(['--verify','out']).mode,'--verify');
  for(const invalid of [
    [],['--verify-options','out','--run'],['--verify-delivery','out','--run'],['--verify-collections','out','--run'],['--verify-clips','out','--run'],['--verify-attributes','out','--run'],['--verify-observers','out','--run'],['--verify-containers','out','--run'],['--verify-style','out','--run'],['--verify-original','out','--run'],['--run','out'],['--verify','out','--run'],['--verify','--run'],args.slice(0,-1),
    args.with(0,'--verify'),args.with(1,''),args.with(2,'physical'),args.with(3,'--help'),
    args.with(4,''),[...args,'../../other.mjs'],
  ])assert.throws(()=>parse(invalid));
});

test('실행 디렉터리의 자료를 빼거나 Chrome 입력을 바꾸면 판정하지 않는다',t=>{
  const dir=workspace(t);
  const item=cases.find(c=>c.name==='inputs');
  const folder=join(root,'spec/internal/evidence',item.record);
  for (const b of ['vite','rspack'])cpSync(join(folder,b),join(dir,b),{recursive:true});
  const result=verifyCase(dir,item);
  assert.equal(result.files,44);
  assert.equal(result.count,37);
  const sample=join(dir,'vite/chrome.json');
  const raw=JSON.parse(readFileSync(sample,'utf8'));
  raw.checks[0][0]='교체';
  writeFileSync(sample,JSON.stringify(raw));
  assert.throws(()=>verifyCase(dir,item),/inputs vite chrome/);
  cpSync(join(folder,'vite/chrome.json'),sample);
  rmSync(join(dir,'rspack/ios-run2.png'));
  assert.throws(()=>verifyCase(dir,item),assert.AssertionError);
});

test('스타일과 상자, 관찰자와 사용자 데이터는 세 배율 모두 대조한다',t=>{
  const dir=workspace(t);
  const counts={
    inline:27,computed:27,indices:27,keywords:28,containers:18,containerbox:18,containerflow:18,
    containerauto:18,containerflex:18,containercolumn:18,containergrid:18,batches:32,displays:19,precision:30,
    names:21,containerline:18,containerrepeat:18,containerimplicit:18,
    margins:42,pixels:21,roots:37,dataset:24,scrollmargin:42,scrollclip:42,
  };
  for(const [name,count] of Object.entries(counts)){
    const item=cases.find(c=>c.name===name);
    const folder=join(root,'spec/internal/evidence',item.record);
    const out=join(dir,name);
    for(const b of ['vite','rspack'])cpSync(join(folder,b),join(out,b),{recursive:true});
    const result=verifyCase(out,item);
    assert.equal(result.files,48);
    assert.equal(result.count,count);
    cpSync(join(out,'rspack/chrome-3.json'),join(out,'rspack/chrome-2.625.json'));
    assert.throws(()=>verifyCase(out,item),new RegExp(name+' rspack chrome-2'));
    rmSync(join(out,'vite/chrome-3.json'));
    assert.throws(()=>verifyCase(out,item),assert.AssertionError);
  }
});

test('문서와 저장소 검사가 현재 입력 수와 보관본 검사를 가리킨다',()=>{
  const spec=readFileSync(join(root,'spec/0009-conformance-scenarios.md'),'utf8');
  const ci=readFileSync(join(root,'tools/ci/regression.sh'),'utf8');
  const count=cases.reduce((n,c)=>n+c.count,0);
  assert.ok(spec.includes(`입력 ${cases.length}종 ${count}행`));
  assert.ok(spec.includes(`모두 ${cases.length*6}개 앱`));
  const line=ci.split('\n').find(row=>row.startsWith('node tools/conformance/dom.mjs --verify '));
  const path=line.split(' ').at(-1);
  assert.ok(path.startsWith('spec/internal/evidence/'));
  assert.ok(spec.includes(path.slice(5)+'/README.md'));
  for(const name of ['options','delivery','collections','clips','attributes','observers','containers','style','original']){
    assert.ok(spec.includes('--verify-'+name));
  }
});

test('웹 접근성 이름의 원문은 세 단계가 모두 있어야 한다',t=>{
  const dir=workspace(t);
  const item=cases.find(c=>c.name==='aria');
  const folder=join(root,'spec/internal/evidence',item.record);
  for(const b of ['vite','rspack'])cpSync(join(folder,b),join(dir,b),{recursive:true});
  const result=verifyCase(dir,item);
  assert.equal(result.files,50);
  assert.equal(result.count,53);
  const file=join(dir,'rspack/web-run1.png.txt');
  const original=readFileSync(file,'utf8');
  assert.match(original,/button "다시 검사"/);
  writeFileSync(file,original.replace('button "다시 검사"','button "확인 시작"'));
  const failed=spawnSync(process.execPath,['packages/cli/scripts/verify-dom.mjs',dir,'aria'],{cwd:root,encoding:'utf8'});
  assert.equal(failed.status,1);
  assert.match(failed.stderr,/AssertionError/);
  rmSync(file);
  assert.throws(()=>verifyCase(dir,item),assert.AssertionError);
});

test('링크 이동과 취소, 첫 문서 순서와 처리기 연결이 어긋난 경우를 검출한다',t=>{
  const row=catalog.find(r=>r.id==='SC-INPUT-001');
  const [script,path]=row.commands.find(([file])=>file.endsWith('routed-click/verify.mjs'));
  const [buttons,records,flag]=row.commands.find(([file])=>file.endsWith('/check-click.mjs'));
  assert.equal(path,'spec/internal/evidence/j12-routed-click-2026-12-29');
  assert.equal(records,path+'/buttons');
  const dir=workspace(t);
  cpSync(join(root,path),dir,{recursive:true});
  const expected=fingerprint(dir);
  assert.equal(expected.files,487);
  function verify(status,ax){
    const args=ax?[join(root,buttons),join(dir,'buttons'),flag]:[join(root,script),dir];
    const result=spawnSync(process.execPath,args,{cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(result.error);
    assert.equal(result.status,status,result.stderr);
    if(status)assert.match(result.stderr,/ERR_ASSERTION/);
  }
  const status=(value,text)=>{value.tree.find(row=>row.label?.startsWith('Log ')).label=text;};
  for(const ax of [false,true])verify(0,ax);
  for(const [key,change] of [
    ['before-react-vite-android/1',r=>status(r,'Log 1 CPXF 1 / 0 0')],
    ['react-vite-ios/1',r=>status(r,'Log 1 CPXF 1 /news 1 1')],
    ['react-rspack-web/2',r=>status(r,'Log 2 CPXF 2 / 0 0')],
    ['vue-vite-android/3',r=>status(r,'Log 3 CADF 3 / 2 0')],
    ['vue-rspack-ios/4',r=>status(r,'Log 4 CSF 4 / 2 0')],
    ['svelte-rspack-web/7',r=>r.snapshot='0'.repeat(64)],
    ['svelte-vite-ios/6',r=>r.tree.find(v=>v.label==='Visit').role='AXButton'],
    ['react-vite-android/build',r=>r.runtime['packages/react/src/document.mjs']='0'.repeat(64)],
    ['vue-vite-ios/build',r=>r.runtime['packages/renderer/src/document.mjs']='0'.repeat(64)],
    ['svelte-vite-android/order',r=>r.steps.reverse()],
    ['mount-before/order',r=>r.steps[0][2]=true],
    ['mount-before/0',r=>r.png='0'.repeat(64)],
    ['buttons/vite/activation',r=>r.rows.at(-1).count='누계 1 1 1'],
    ['buttons/rspack/activation',r=>r.rows[1].accepted=true],
  ]){
    const file=join(dir,key+'.json'),raw=readFileSync(file),data=JSON.parse(raw);
    change(data);
    writeFileSync(file,JSON.stringify(data,null,2)+'\n');
    assert.notDeepEqual(fingerprint(dir),expected);
    try{verify(1,key.startsWith('buttons/'));}finally{writeFileSync(file,raw);}
  }
  assert.deepEqual(fingerprint(dir),expected);
  for(const ax of [false,true])verify(0,ax);
});

test('웹 터치 기록에서 실제 입력과 콜백 주입, 재지정 대조군의 훼손을 거부한다',t=>{
  const dir=join(workspace(t),'terminal');
  const source=catalog.find(r=>r.id==='SC-INPUT-001').paths.find(p=>p.endsWith('/s08-web-terminal-2026-12-30'));
  cpSync(join(root,source),dir,{recursive:true});
  const verify=join(root,'packages/cli/scripts/guard/terminal/verify.mjs');
  for(const [mode,mutate] of [
    ['original',r=>{r.live.rows[0].events[0][1]=false;}],
    ['original',r=>{r.live.rows[5].rejection=null;}],
    ['browser',r=>{r.live.rows[8].count='2';}],
    ['default',r=>{r.injected[3][3].pop();}],
    ['default',r=>{r.injected[8][3]=['prevent','stop'];}],
  ]){
    const file=join(dir,'vite-react-'+mode+'.json');
    const bytes=readFileSync(file);
    const data=JSON.parse(bytes);
    mutate(data);
    writeFileSync(file,JSON.stringify(data));
    const proc=spawnSync(process.execPath,[verify,dir],{cwd:root,encoding:'utf8',timeout:60000});
    assert.ifError(proc.error);
    assert.equal(proc.status,1);
    assert.match(proc.stderr,/AssertionError \[ERR_ASSERTION\]/);
    assert.match(proc.stderr,/terminal\/verify\.mjs/);
    writeFileSync(file,bytes);
  }
});

test('웹 터치에서 링크 교체와 주소 변경 전후의 호출·기본 이동·취소 판정을 구분한다',t=>{
  const previous='before/vite-react-default',current='after/vite-react-default';
  checkInputRecords(t,'spec/internal/evidence/s08-link-tap-2026-12-31',
    'packages/cli/scripts/guard/links/verify.mjs',25,[
      [previous,r=>{r.rows[2].hash='';}],
      [previous,r=>{r.rows[7].count--;}],
      [current,r=>{r.rows[2].events[2][5]=false;}],
      [current,r=>{r.rows[3].events[0][3]=false;}],
      [current,r=>{r.rows[4].after[2]=true;}],
      [current,r=>{r.rows[5].hash='#two';}],
      [current,r=>{r.rows[6].events[2][1]++;}],
      [current,r=>{r.rows[7].after[1]='#one';}],
      [current,r=>{r.rows[8].count++;}],
      [current,r=>{r.rows[9].after[3]=true;}],
      [current,r=>{r.rows[10].events[1][0]='pointerup';}],
      [current,r=>{r.rows[11].hash='';}],
      ['after/rspack-vue-browser',r=>{r.rows[7].hash='';}],
      ['after/rspack-svelte-default',r=>{r.handler=null;}],
      ['sources',r=>{r['packages/platform/src/touch.mjs']='';}],
    ],'SC-INPUT-001');
});

test('입력값 세션의 순서, 초기값과 복제, 연결된 비교 코드의 훼손을 거부한다',t=>{
  const script='packages/cli/scripts/input-range/verify-values.mjs';
  const row=catalog.find(item=>item.id==='SC-KEYBOARD-001');
  const paths=[
    "spec/internal/evidence/u06-range-text-2026-12-31",
    "spec/internal/evidence/c20-custom-validity-2026-12-31",
    "spec/internal/evidence/u06-input-default-value-2027-01-01",
    "spec/internal/evidence/u06-input-kinds-2027-01-01",
    "spec/internal/evidence/c20-url-validity-2027-01-01",
    "spec/internal/evidence/c20-email-validity-2027-01-01",
    "spec/internal/evidence/u06-input-modes-2027-01-01",
    "spec/internal/evidence/u06-number-value-2027-01-01",
    "spec/internal/evidence/c20-number-validity-2027-01-01",
  ];
  assert.deepEqual(row.commands.filter(([file])=>file===script),[[script,...paths]]);
  const dir=workspace(t);
  const copies=paths.map((path,i)=>{
    const copy=join(dir,String(i));
    cpSync(join(root,path),copy,{recursive:true});
    assert.deepEqual(fingerprint(copy),pinned[path]);
    return copy;
  });
  const run=(status,inputs=copies)=>{
    const r=spawnSync(process.execPath,[join(root,script),...inputs],{encoding:'utf8',timeout:30000});
    assert.ifError(r.error);
    assert.equal(r.status,status,r.stderr);
    if(status)assert.match(r.stderr,/ERR_ASSERTION/);
  };
  run(0);
  run(0,copies.slice(0,3));
  run(0,copies.slice(0,4));
  run(0,copies.slice(0,5));
  run(0,copies.slice(0,6));
  run(0,copies.slice(0,7));
  run(0,copies.slice(0,8));
  run(1,[...copies.slice(0,7),copies[8],copies[7]]);
  run(1,[...copies.slice(0,6),copies[7],copies[6]]);
  run(1,[...copies.slice(0,5),copies[6],copies[5]]);
  run(1,[...copies.slice(0,4),copies[5],copies[4]]);
  run(1,[...copies.slice(0,3),copies[4],copies[3]]);
  run(1,copies.slice(0,2));
  run(1,[...copies,copies[3]]);
  run(1,[copies[0],copies[2],copies[1],copies[3]]);
  run(1,[copies[0],copies[1],copies[3],copies[2]]);
  for(const [index,base,change] of [
    [0,'chrome',o=>o.observation.results[33][4]--],
    [0,'sessions',o=>o.sessions.reverse()],
    [0,'sessions',o=>o.fixtureSha256=o.bundleSha256],
    [1,'chrome',o=>o.rows[11][1]=o.rows[10][1]],
    [1,'chrome',o=>o.rows[22][4].reverse()],
    [1,'sessions',o=>o.runs[0].stdout='browser_apis=matched'],
    [1,'sessions',o=>o.sha256['custom.js']=o.sha256['limits.js']],
    [2,'chrome',o=>o.rows[12][3]=o.rows[12][2]],
    [2,'chrome',o=>o.rows[18][3]='preset'],
    [2,'sessions',o=>o.runs.pop()],
    [2,'sessions',o=>o.runs[3].round=2],
    [2,'sessions',o=>o.runs[4].executable='android-session'],
    [2,'sessions',o=>o.runs[5].script='value.js'],
    [2,'sessions',o=>o.sha256['range.js']=o.sha256['validity.js']],
    [2,'sessions',o=>o.sha256['ios-session']=o.sha256['android-session']],
    [2,'sessions',o=>o.v8='0'.repeat(40)],
    [3,'chrome',o=>o.rows[23][2]='text'],
    [3,'chrome',o=>o.rows[53][8]='forward'],
    [3,'chrome',o=>o.rows[101][5]='ok'],
    [3,'chrome',o=>o.rows[120][5]=' ab cd '],
    [3,'chrome',o=>o.rows[155][6]=5],
    [3,'chrome',o=>o.rows[173][9]=false],
    [3,'chrome',o=>o.rows[177][1]='TypeError'],
    [3,'chrome',o=>o.rows[181][5]='abc'],
    [3,'chrome',o=>o.rows[195][5]='after'],
    [3,'chrome',o=>o.rows[197][6]=3],
    [3,'chrome',o=>o.rows[198][5]='abc'],
    [3,'chrome',o=>o.rows[203][5]='abc'],
    [3,'chrome',o=>o.rows[37][4]='other'],
    [3,'sessions',o=>o.runs.pop()],
    [3,'sessions',o=>o.runs[6].round=1],
    [3,'sessions',o=>o.runs[13].device=o.runs[0].device],
    [3,'sessions',o=>o.runs[22].script='previous.js'],
    [3,'sessions',o=>o.runs[23].stdout='browser_apis=matched'],
    [3,'sessions',o=>o.v8='0'.repeat(40)],
    [3,'sessions',o=>o.sha256['ios-session']=o.sha256['android-session']],
    [3,'sessions',o=>o.sha256['android-session']=JSON.parse(
      readFileSync(join(copies[2],'sessions.json'))).sha256['ios-session']],
    ...['kinds.js','limits.js','previous.js','range.js','validity.js','value.js','ios.gn','android.gn']
      .map(name=>[3,'sessions',o=>o.sha256[name]='0'.repeat(64)]),
    [4,'chrome',o=>o.rows[1][1]='100011011'],
    [4,'chrome',o=>o.rows[6][1]=o.rows[8][1]],
    [4,'chrome',o=>o.rows[11][1]=o.rows[19][1]],
    [4,'chrome',o=>o.rows[29][1]=o.rows[30][1]],
    [4,'chrome',o=>o.rows[45][3].pop()],
    [4,'chrome',o=>o.rows[49][2]='default'],
    [4,'chrome',o=>o.rows[50][1]=o.rows[49][1]],
    [4,'chrome',o=>o.rows[51][1]=o.rows[54][1]],
    [4,'chrome',o=>o.rows[55][2]='default'],
    [4,'chrome',o=>o.rows[56][1]=o.rows[57][1]],
    [4,'chrome',o=>o.rows[58][3][0][0]=false],
    [4,'chrome',o=>o.rows[59][3][2]=0],
    [4,'chrome',o=>o.rows[60][6]='ok'],
    [4,'sessions',o=>o.runs.pop()],
    [4,'sessions',o=>o.runs[7].round=1],
    [4,'sessions',o=>o.runs[14].executable='ios-session'],
    [4,'sessions',o=>o.runs[20].script='kinds.js'],
    [4,'sessions',o=>o.runs[27].stdout='browser_apis=matched'],
    [4,'sessions',o=>o.v8='0'.repeat(40)],
    [4,'sessions',o=>o.sha256['android-session']=JSON.parse(
      readFileSync(join(copies[3],'sessions.json'))).sha256['ios-session']],
    ...['url.js','kinds.js','limits.js','previous.js','range.js','validity.js','value.js','ios.gn','android.gn']
      .map(name=>[4,'sessions',o=>o.sha256[name]='0'.repeat(64)]),
    [5,'chrome',o=>o.rows[1][1]='100011011'],
    [5,'chrome',o=>o.rows[2][3]=o.rows[3][3]],
    [5,'chrome',o=>o.rows[3][1]=o.rows[2][1]],
    [5,'chrome',o=>o.rows[42][1]=o.rows[43][1]],
    [5,'chrome',o=>o.rows[47][1]=o.rows[49][1]],
    [5,'chrome',o=>o.rows[52][3].pop()],
    [5,'chrome',o=>o.rows[60][3].splice(4,1)],
    [5,'chrome',o=>o.rows[62][2]='default'],
    [5,'chrome',o=>o.rows[63][1]=o.rows[62][1]],
    [5,'chrome',o=>o.rows[65][2]='default'],
    [5,'chrome',o=>o.rows[67][1]=o.rows[66][1]],
    [5,'chrome',o=>o.rows[69][3][0][4]=false],
    [5,'chrome',o=>o.rows[70][3].push(44)],
    [5,'chrome',o=>o.rows[71][4][2]='a@b,c@d'],
    [5,'chrome',o=>o.rows[74][3][2]='d@e,b@c'],
    [5,'chrome',o=>o.rows[79][1][1]=true],
    [5,'sessions',o=>o.runs.pop()],
    [5,'sessions',o=>o.runs[9].round=1],
    [5,'sessions',o=>o.runs[18].executable='ios-session'],
    [5,'sessions',o=>o.runs[19].device=o.runs[3].device],
    [5,'sessions',o=>o.runs[1].script='url.js'],
    [5,'sessions',o=>o.runs[35].stdout='browser_apis=matched'],
    [5,'sessions',o=>o.v8='0'.repeat(40)],
    [5,'sessions',o=>o.sha256['android-session']=JSON.parse(
      readFileSync(join(copies[4],'sessions.json'))).sha256['ios-session']],
    ...['email.js','mail-limits.js','url.js','kinds.js','limits.js','previous.js','range.js','validity.js','value.js','ios.gn','android.gn']
      .map(name=>[5,'sessions',o=>o.sha256[name]='0'.repeat(64)]),
    [6,'chrome',o=>o.rows[0][1][3]=''],
    [6,'chrome',o=>o.rows[2][1][1]='old'],
    [6,'chrome',o=>o.rows[2][2][2]='old'],
    [6,'chrome',o=>o.rows[3][1][1]=''],
    [6,'chrome',o=>o.rows[4][2][4].reverse()],
    [6,'chrome',o=>o.rows[5][3][5]=1],
    [6,'chrome',o=>o.rows[6][4][3]=' old\r\n '],
    [6,'chrome',o=>o.rows[8][2][1]='a@b, c@d'],
    [6,'chrome',o=>o.rows[10][2][1][1]='ab'],
    [6,'chrome',o=>o.rows[55][1][1]=''],
    [6,'chrome',o=>o.rows[62][1][1]='on'],
    [6,'chrome',o=>o.rows[66][1][3]='on'],
    [6,'chrome',o=>o.rows[79][1][1]='secret'],
    [6,'chrome',o=>o.rows[81][3][4].push('value')],
    [6,'chrome',o=>o.rows[82][2][3]=''],
    [6,'chrome',o=>o.rows[87][2][0]=''],
    [6,'chrome',o=>o.rows[87][3][0]='InvalidStateError'],
    [6,'chrome',o=>o.rows[88][1][1]='foo'],
    [6,'chrome',o=>o.rows[89][1]='TypeError'],
    [6,'sessions',o=>o.runs.pop()],
    [6,'sessions',o=>o.runs[11].round=1],
    [6,'sessions',o=>o.runs[22].executable='ios-session'],
    [6,'sessions',o=>o.runs[29].device=o.runs[3].device],
    [6,'sessions',o=>o.runs[1].script='url.js'],
    [6,'sessions',o=>o.runs[43].stdout='browser_apis=matched'],
    [6,'sessions',o=>o.v8='0'.repeat(40)],
    [6,'sessions',o=>o.sha256['android-session']=JSON.parse(
      readFileSync(join(copies[5],'sessions.json'))).sha256['ios-session']],
    ...['modes.js','value-limits.js','email.js','mail-limits.js','url.js','kinds.js','limits.js',
      'previous.js','range.js','validity.js','value.js','ios.gn','android.gn']
      .map(name=>[6,'sessions',o=>o.sha256[name]='0'.repeat(64)]),
    [7,'chrome',o=>o.rows[0][1]='xx'],
    [7,'chrome',o=>o.rows[6][2][2]='-0'],
    [7,'chrome',o=>o.rows[14][3][1]='100'],
    [7,'chrome',o=>o.rows[25][2][1]='1e309'],
    [7,'chrome',o=>o.rows[55][3][2]='NaN'],
    [7,'chrome',o=>o.rows[58][3][1]='11'],
    [7,'chrome',o=>o.rows[59][1]='InvalidStateError'],
    [7,'chrome',o=>o.rows[74][1]=''],
    [7,'chrome',o=>o.rows[75][1][1]=''],
    [7,'chrome',o=>o.rows[76][3][1]=' 7 '],
    [7,'chrome',o=>o.rows[82][2][3]='7'],
    [7,'chrome',o=>o.rows[93][4]=''],
    [7,'chrome',o=>o.rows[99][2][1]='12'],
    [7,'chrome',o=>o.rows[117][5].reverse()],
    [7,'chrome',o=>o.rows[118][2]='old'],
    [7,'chrome',o=>o.rows[122][2]='TypeError'],
    [7,'chrome',o=>o.rows[127][1]++],
    [7,'chrome',o=>o.rows[128][2]=''],
    [7,'chrome',o=>o.rows[129][2][0]='text'],
    [7,'chrome',o=>o.rows[130][1]=''],
    [7,'chrome',o=>o.rows[131][1]++],
    [7,'sessions',o=>o.runs.pop()],
    [7,'sessions',o=>o.runs[13].round=1],
    [7,'sessions',o=>o.runs[26].executable='ios-session'],
    [7,'sessions',o=>o.runs[27].device=o.runs[0].device],
    [7,'sessions',o=>o.runs[30].script='url.js'],
    [7,'sessions',o=>o.runs[51].stdout='browser_apis=matched'],
    [7,'sessions',o=>o.v8='0'.repeat(40)],
    [7,'sessions',o=>o.sha256['ios-session']=JSON.parse(
      readFileSync(join(copies[6],'sessions.json'))).sha256['android-session']],
    ...['number.js','number-limits.js','modes.js','value-limits.js','email.js','mail-limits.js',
      'url.js','limits.js','kinds.js','value.js','range.js','validity.js','previous.js','ios.gn','android.gn']
      .map(name=>[7,'sessions',o=>o.sha256[name]='0'.repeat(64)]),
    [8,'chrome',o=>o.rows[0][6]='100000001100011'],
    [8,'chrome',o=>o.rows[1][6]=o.rows[0][6]],
    [8,'chrome',o=>o.rows[2][1]='0.5'],
    [8,'chrome',o=>o.rows[6][2]='0.25'],
    [8,'chrome',o=>o.rows[8][4]='3'],
    [8,'chrome',o=>o.rows[9][6]=o.rows[8][6]],
    [8,'chrome',o=>o.rows[10][7]='default'],
    [8,'chrome',o=>o.rows[11][6]=o.rows[10][6]],
    [8,'chrome',o=>o.rows[14][6]=o.rows[15][6]],
    [8,'chrome',o=>o.rows[18][0]='repaired'],
    [8,'chrome',o=>o.rows[19][3][0][2]=false],
    [8,'chrome',o=>o.rows[21][3]='2'],
    [8,'chrome',o=>o.rows[25][4]='2'],
    [8,'chrome',o=>o.rows[29][5]='any'],
    [8,'chrome',o=>o.rows[83][6]=o.rows[85][6]],
    [8,'chrome',o=>o.rows[98][6]=o.rows[99][6]],
    [8,'chrome',o=>o.rows[107][6]=o.rows[108][6]],
    [8,'chrome',o=>o.rows[127][6]='100000001101010'],
    [8,'sessions',o=>o.runs.pop()],
    [8,'sessions',o=>o.runs[15].round=1],
    [8,'sessions',o=>o.runs[30].executable='ios-session'],
    [8,'sessions',o=>o.runs[31].device=o.runs[0].device],
    [8,'sessions',o=>o.runs[32].script='url.js'],
    [8,'sessions',o=>o.runs[59].stdout='browser_apis=matched'],
    [8,'sessions',o=>o.v8='0'.repeat(40)],
    [8,'sessions',o=>o.sha256['ios-session']=JSON.parse(
      readFileSync(join(copies[7],'sessions.json'))).sha256['android-session']],
    ...['constraints.js','constraints-limits.js','number.js','number-limits.js','modes.js',
      'value-limits.js','email.js','mail-limits.js','url.js','limits.js','kinds.js','value.js',
      'range.js','validity.js','previous.js','ios.gn','android.gn']
      .map(name=>[8,'sessions',o=>o.sha256[name]='0'.repeat(64)]),
  ]){
    const file=join(copies[index],base+'.json');
    const original=readFileSync(file);
    const data=JSON.parse(original);
    change(data);
    writeFileSync(file,JSON.stringify(data,null,2)+'\n');
    try{run(1);}finally{writeFileSync(file,original);}
  }
  for(const [i,path] of paths.entries())assert.deepEqual(fingerprint(copies[i]),pinned[path]);
  run(0);
});

function checkInputRecords(t,path,script,count,mutations,scenario='SC-KEYBOARD-001'){
  const row=catalog.find(item=>item.id===scenario);
  assert.ok(row.paths.includes(path));
  assert.deepEqual(row.commands.filter(([file])=>file===script),[[script,path]]);
  const dir=workspace(t);
  cpSync(join(root,path),dir,{recursive:true});
  const original=fingerprint(dir);
  assert.equal(original.files,count);
  const run=status=>{
    const result=spawnSync(process.execPath,[join(root,script),dir],{cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(result.error);
    assert.equal(result.status,status,result.stderr);
    if(status)assert.match(result.stderr,/ERR_ASSERTION/);
  };
  run(0);
  for(const [relative,change] of mutations){
    const file=join(dir,relative+'.json'),bytes=readFileSync(file);
    const data=JSON.parse(bytes);
    change(data);
    writeFileSync(file,JSON.stringify(data,null,2)+'\n');
    try{
      assert.notDeepEqual(fingerprint(dir),original);
      run(1);
    }finally{writeFileSync(file,bytes);}
  }
  assert.deepEqual(fingerprint(dir),original);
  run(0);
}

const label=(prefix,from,to)=>r=>{
  const item=r.tree.find(x=>x.label?.startsWith(prefix+' '));
  item.label=item.label.replace(from,to);
};

test('선택 방향의 즉시 조회와 후속 조회, 중복 알림과 교체 결과를 개별 검증한다',t=>{
  checkInputRecords(t,'spec/internal/evidence/u06-direction-2026-12-30',
    'packages/cli/scripts/selection-direction/verify.mjs',159,[
      ['before-react-vite-ios/blurred',label('Later','13n','13b')],
      ['before-react-vite-android/focused',label('Events','22','11')],
      ['react-vite-web/blurred',r=>r.selection[3]=true],
      ['react-rspack-web/focused',r=>r.selection[2]='none'],
      ['svelte-rspack-web/replace',r=>r.selection[0]++],
      ['vue-rspack-web/focused',r=>r.snapshot='0'.repeat(64)],
      ['vue-vite-android/blurred',label('Request','22b','22f')],
      ['svelte-rspack-android/focused',label('Later','22f','22b')],
      ['vue-rspack-ios/focused',label('Later','13b','13n')],
      ['react-rspack-ios/blurred',label('Events','11','22')],
      ['svelte-vite-android/blurred',label('Events','00','11')],
      ['react-rspack-android/focused',r=>r.tree.find(n=>n.label==='Code').focused=false],
      ['vue-vite-ios/replace',label('State','a7bc','a💙7bc')],
      ['svelte-vite-ios/replace',r=>r.tree.find(n=>n.label==='Code').value='a💙7bc'],
      ['react-vite-ios/replace',label('Later','22n','22b')],
      ['vue-vite-web/replace',r=>r.png='0'.repeat(64)],
      ['svelte-rspack-ios/build',r=>r.inputs['trace.js']='0'.repeat(64)],
      ['react-vite-android/build',r=>r.dex='0'.repeat(64)],
      ['react-vite-ios/build',r=>r.files[0].bytes++],
      ['payload',r=>Object.values(r)[0].fixture=true],
      ['payload',r=>Object.values(r)[1].binary='0'.repeat(64)],
      ['payload',r=>Object.values(r)[2].diagnostic=true],
    ]);
});

test('포커스 이동에서 두 편집기의 관계와 전파, 앱과 OS 상태를 대조한다',t=>{
  checkInputRecords(t,'spec/internal/evidence/j12-editor-focus-2026-12-30',
    'packages/cli/scripts/editor-focus/verify.mjs',373,[
      ['before-react-vite-android/first',label('Events','-','FI')],
      ['before-react-vite-ios/edit',label('State','?','A')],
      ['unpaired-react-vite-android/second',label('Links','------','--BBAA')],
      ['unpaired-react-vite-ios/back',label('Links','----------','--BBAAAABB')],
      ['react-vite-web/ready',r=>r.active='a'],
      ['vue-rspack-web/leave',r=>r.active='b'],
      ['svelte-vite-web/back',r=>r.snapshot='0'.repeat(64)],
      ['react-rspack-web/second',label('State','B 6','A 6')],
      ['vue-vite-web/same',label('Events','FI','FIFI')],
      ['react-vite-android/edit',label('State','1 0','0 0')],
      ['vue-rspack-android/second',label('Events','BOfi','fiBO')],
      ['svelte-rspack-android/back',label('Links','AABB','BBAA')],
      ['vue-vite-android/leave',r=>r.tree.find(n=>n.label==='First').focused=true],
      ['svelte-vite-android/second',r=>r.tree.find(n=>n.label==='Second').focused=false],
      ['svelte-rspack-ios/edit',r=>r.tree.find(n=>n.label==='First').value='a'],
      ['vue-rspack-ios/second',r=>r.tree.find(n=>n.label==='Second').enabled=false],
      ['react-vite-ios/back',label('State','10 5','10 10')],
      ['vue-vite-ios/first',label('State','0 0','0 1')],
      ['react-vite-ios/same',r=>r.tree.pop()],
      ['svelte-vite-ios/leave',label('App','FBfbFB','FBFB')],
      ['react-rspack-ios/second',r=>r.png='0'.repeat(64)],
      ['svelte-rspack-ios/build',r=>r.inputs['trace.js']='0'.repeat(64)],
      ['react-vite-android/build',r=>r.dex='0'.repeat(64)],
      ['react-vite-ios/build',r=>r.files[0].bytes++],
      ['payload',r=>Object.values(r)[0].fixture=true],
      ['payload',r=>Object.values(r)[1].binary='0'.repeat(64)],
    ]);
});

test('탭의 적중 경로, 해제, 비활성 버튼, 드래그와 복원 기록의 손상을 검출한다',t=>{
  checkInputRecords(t,'spec/internal/evidence/c20-tap-state-2026-12-30',
    'packages/cli/scripts/tap-state/verify.mjs',264,[
      ['time',r=>r.rows.find(row=>row[0]==='up')[2].pop()],
      ['mouse',r=>r.rows.find(row=>row[0]==='js')[4][0][1]=true],
      ['variants',r=>r.rows.find(row=>row[0]==='short2Up')[3]='none'],
      ['react-vite-web/first',r=>r.events[2][4]=''],
      ['react-vite-web/drag',r=>r.events[1][0]='pointerup'],
      ['react-vite-web/off',r=>r.events.push(['click',true,'touch','C','C'])],
      ['vue-rspack-android/again',r=>r.tree[5].label='ABA ABA --- A -A-B-A-'],
      ['svelte-vite-ios/off',r=>r.tree[3].enabled=true],
      ['svelte-rspack-ios/second',r=>r.tree[4].frame.width=160],
      ['vue-vite-android/second',r=>r.point[1]++],
      ['before-react-vite-android/again',r=>r.tree[5].label='ABA ABA --- A -A-B-C-A-'],
      ['react-rspack-web/build',r=>r.inputs['trace.js']='0'.repeat(64)],
    ],'SC-INPUT-001');
});

test('탭 복원 기록과 파일 해시가 맞아도 다른 배경색을 표시한 화면은 거부한다',t=>{
  const dir=workspace(t);
  const evidence=join(root,'spec/internal/evidence');
  cpSync(join(evidence,'c20-tap-state-2026-12-30'),dir,{recursive:true});
  const other=join(evidence,'c20-editor-eligibility-2026-12-30/react-vite-android/ready');
  const file=join(dir,'before-react-vite-android/again');
  const row=JSON.parse(readFileSync(file+'.json'));
  row.png=JSON.parse(readFileSync(other+'.json')).png;
  writeFileSync(file+'.png',readFileSync(other+'.png'));
  writeFileSync(file+'.json',JSON.stringify(row));
  const result=spawnSync(process.execPath,['packages/cli/scripts/tap-state/verify.mjs',dir],
    {cwd:root,encoding:'utf8',timeout:30000});
  assert.ifError(result.error);
  assert.equal(result.status,1);
  assert.match(result.stderr,/before-react-vite-android\/again 표시 복원/);
  assert.equal(result.stdout,'');
});

test('유효성 검사 대상과 현재 값, 신뢰된 invalid와 취소 뒤 결과를 구별한다',t=>{
  checkInputRecords(t,'spec/internal/evidence/c20-validity-2026-12-31',
    'packages/cli/scripts/validity/verify.mjs',398,[
      ['chrome',r=>r.rows.datalist='00100111'],
      ['chrome',r=>r.results[0]=true],
      ['chrome',r=>r.events[1][4]=false],
      ['chrome',r=>r.identity[3]=false],
      ['react-vite-web/typed',r=>r.matches[1]=true],
      ['react-vite-web/locked',r=>r.matches[3]=true],
      ['react-vite-android/erased',label('State','110010CT','110010TC')],
      ['vue-rspack-android/typed',r=>r.tree.find(x=>x.label==='Code').value=''],
      ['vue-vite-ios/restored',label('State','001001','110010')],
      ['svelte-vite-android/build',r=>r.device.app='dev.spinon.preview.p0000000000000000'],
      ['svelte-rspack-ios/optional',label('State','110010CT','101101-')],
    ]);
});

test('입력 내용과 파일 지문을 맞춰도 값 삭제 직후의 색을 재사용하면 거부한다',t=>{
  const dir=workspace(t);
  cpSync(join(root,'spec/internal/evidence/c20-validity-2026-12-31'),dir,{recursive:true});
  const folder=join(dir,'react-vite-android');
  const file=join(folder,'typed.json');
  const row=JSON.parse(readFileSync(file));
  const other=JSON.parse(readFileSync(join(folder,'erased.json')));
  writeFileSync(join(folder,'typed.png'),readFileSync(join(folder,'erased.png')));
  row.png=other.png;
  writeFileSync(file,JSON.stringify(row));
  const result=spawnSync(process.execPath,['packages/cli/scripts/validity/verify.mjs',dir],
    {cwd:root,encoding:'utf8',timeout:30000});
  assert.ifError(result.error);
  assert.equal(result.status,1);
  assert.match(result.stderr,/react-vite-android\/typed 표시 영역 Rule/);
});

test('필수 속성과 선택자, 제출 여부와 독립적인 필수 표시를 대조한다',t=>{
  checkInputRecords(t,'spec/internal/evidence/c20-required-2026-12-31',
    'packages/cli/scripts/required/verify.mjs',272,[
      ['chrome',r=>r.rows['type=hidden'][1]='101'],
      ['react-vite-web/ready',r=>r.matches[1]=true],
      ['react-vite-web/locked',r=>r.matches[0]=false],
      ['react-vite-android/disabled',r=>r.tree.find(x=>x.label==='Code').enabled=true],
      ['react-vite-ios/restored',label('State','101','010')],
      ['vue-vite-android/build',r=>r.device.app='dev.spinon.preview.p0000000000000000'],
      ['vue-rspack-ios/needed',r=>r.tree.find(x=>x.label==='Code').value=''],
      ['svelte-rspack-ios/done',label('State','010','101')],
    ]);
});

test('필수 입력의 상태와 지문이 맞아도 앞 단계의 배경색이 남으면 거부한다',t=>{
  const dir=workspace(t);
  cpSync(join(root,'spec/internal/evidence/c20-required-2026-12-31'),dir,{recursive:true});
  const folder=join(dir,'react-vite-android');
  const file=join(folder,'disabled.json');
  const row=JSON.parse(readFileSync(file));
  const other=JSON.parse(readFileSync(join(folder,'locked.json')));
  writeFileSync(join(folder,'disabled.png'),readFileSync(join(folder,'locked.png')));
  row.png=other.png;
  writeFileSync(file,JSON.stringify(row));
  const result=spawnSync(process.execPath,['packages/cli/scripts/required/verify.mjs',dir],
    {cwd:root,encoding:'utf8',timeout:30000});
  assert.ifError(result.error);
  assert.equal(result.status,1);
  assert.match(result.stderr,/react-vite-android\/disabled 표시 영역 Edit/);
});

test('읽기 전용, 비활성, 안내 문구 복원과 편집 중 조회가 다르면 거부한다',t=>{
  checkInputRecords(t,'spec/internal/evidence/c20-editor-eligibility-2026-12-30',
    'packages/cli/scripts/editor-eligibility/verify.mjs',390,[
      ['chrome',r=>r.rows.find(x=>x[0]==='readonly')[2]=1],
      ['react-vite-web/ready',r=>r.matches[2]=false],
      ['react-vite-web/edit',r=>r.matches[2]=true],
      ['react-vite-web/absent',r=>r.matches[2]=true],
      ['react-vite-android/edit',r=>r.tree.find(x=>x.label==='Code').focused=false],
      ['react-vite-android/locked',r=>r.tree.find(x=>x.label==='Code').enabled=false],
      ['react-vite-android/disabled',r=>r.tree.find(x=>x.label==='Code').enabled=true],
      ['react-vite-android/both',r=>r.tree.find(x=>x.label==='Code').value='Hint'],
      ['react-vite-ios/absent',r=>r.tree.find(x=>x.label==='Code').value='Hint'],
      ['react-vite-ios/done',label('State','W-W-','WHW-')],
      ['vue-rspack-web/build',r=>r.inputs['trace.js']='0'.repeat(64)],
      ['svelte-rspack-ios/restored',r=>r.tree.find(x=>x.label==='Hint').frame.width=0],
      ['before-react-vite-ios/done',label('State','-!!','W-')],
    ]);
});

test('조회가 맞아도 비활성 단계의 안내 문구 배경이 사라지면 거부한다',t=>{
  const dir=workspace(t);
  cpSync(join(root,'spec/internal/evidence/c20-editor-eligibility-2026-12-30'),dir,{recursive:true});
  const folder=join(dir,'react-vite-android');
  const file=join(folder,'disabled.json');
  const row=JSON.parse(readFileSync(file));
  const other=JSON.parse(readFileSync(join(folder,'both.json')));
  writeFileSync(join(folder,'disabled.png'),readFileSync(join(folder,'both.png')));
  row.png=other.png;
  writeFileSync(file,JSON.stringify(row));
  const result=spawnSync(process.execPath,['packages/cli/scripts/editor-eligibility/verify.mjs',dir],
    {cwd:root,encoding:'utf8',timeout:30000});
  assert.ifError(result.error);
  assert.equal(result.status,1);
  assert.match(result.stderr,/react-vite-android\/disabled 표시 영역 1/);
});

test('포커스 표시와 공통 조상, 입력 전파 및 편집기 응답이 다르면 거부한다',t=>{
  checkInputRecords(t,'spec/internal/evidence/c20-editor-state-2026-12-30',
    'packages/cli/scripts/editor-state/verify.mjs',343,[
      ['react-vite-web/ready',r=>r.active='a'],
      ['react-vite-web/first',r=>r.tree.find(x=>x.label==='Ring -').frame.width-=16],
      ['react-vite-web/back',label('State','-','6 1 0')],
      ['react-vite-web/leave',label('Match','AA--BB','AABBBB')],
      ['react-vite-android/first',r=>r.tree.find(x=>x.label==='First').focused=false],
      ['react-vite-android/edit',r=>r.tree.find(x=>x.label==='First').value='7a'],
      ['react-vite-android/leave',label('Within','YYYYYYYYYYnn','YYnnYYnnYYnn')],
      ['react-vite-android/leave',label('Ring','BB','--')],
      ['react-vite-ios/same',r=>r.tree.pop()],
      ['react-vite-ios/leave',label('Within','nn','YY')],
      ['react-vite-ios/leave',label('State','6 1 0','6 1 1')],
      ['vue-rspack-web/build',r=>r.inputs['App.css']='0'.repeat(64)],
      ['svelte-vite-android/second',r=>r.tree.find(x=>x.label==='Second').enabled=false],
      ['svelte-rspack-ios/build',r=>r.binary='0'.repeat(64)],
      ['before-react-vite-ios/leave',label('State','12','0')],
    ]);
});

test('앱 상태와 화면 해시가 맞더라도 다른 입력의 CSS가 표시되면 거부한다',t=>{
  const dir=workspace(t);
  const path='spec/internal/evidence/c20-editor-state-2026-12-30';
  cpSync(join(root,path),dir,{recursive:true});
  const folder=join(dir,'react-vite-android');
  const file=join(folder,'first.json');
  const row=JSON.parse(readFileSync(file));
  const other=JSON.parse(readFileSync(join(folder,'second.json')));
  writeFileSync(join(folder,'first.png'),readFileSync(join(folder,'second.png')));
  row.png=other.png;
  writeFileSync(file,JSON.stringify(row));
  const result=spawnSync(process.execPath,['packages/cli/scripts/editor-state/verify.mjs',dir],
    {cwd:root,encoding:'utf8',timeout:30000});
  assert.ifError(result.error);
  assert.equal(result.status,1);
  assert.match(result.stderr,/react-vite-android\/first 표시 영역 0/);
});

test('글꼴 목록의 인용과 복원, 긴 이름 및 변경 전 실패를 별도로 확인한다',t=>{
  const item=catalog.find(row=>row.id==='SC-CSSOM-001');
  const extra='spec/internal/evidence/c29-font-family-2026-12-30';
  const script='packages/cli/scripts/dom/verify-families.mjs';
  assert.ok(item.paths.includes(extra));
  assert.deepEqual(item.commands.filter(([file])=>file===script),[[script,extra]]);
  const dir=workspace(t);
  cpSync(join(root,extra),dir,{recursive:true});
  const expected=fingerprint(dir);
  assert.equal(expected.files,217);
  const run=code=>{
    const result=spawnSync(process.execPath,[script,dir],{cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(result.error);
    assert.equal(result.status,code,result.stderr);
    if(code)assert.match(result.stderr,/AssertionError/);
  };
  run(0);
  // 모든 배율과 번들러의 비교 기준이 같은 방식으로 바뀌어도 잘못된 기대값을 검출해야 한다.
  for(const [label,wrong] of [['변경 계산','serif'],['복원 긴 이름',2048],['인용','A,B']]){
    const saved=new Map();
    for(const key of ['before/vite','vite','rspack']){
      for(const file of ['chrome','chrome-2.625','chrome-3']){
        const path=join(dir,key,file+'.json');
        const raw=readFileSync(path);
        saved.set(path,raw);
        const data=JSON.parse(raw);
        data.checks.find(row=>row[0]===label)[1]=wrong;
        writeFileSync(path,JSON.stringify(data));
      }
    }
    run(1);
    for(const [path,raw] of saved)writeFileSync(path,raw);
  }
  for(const [name,change] of [
    ['before/vite/android-run2.json',data=>{data.length=0;}],
    ['before/vite/ios-build.json',data=>{data.input='0'.repeat(64);}],
    ['payload.json',data=>{data.rspack.ios['shell.html']='1'.repeat(64);}],
  ]){
    const file=join(dir,name);
    const raw=readFileSync(file);
    const data=JSON.parse(raw);
    change(data);
    writeFileSync(file,JSON.stringify(data));
    run(1);
    writeFileSync(file,raw);
  }
  assert.deepEqual(fingerprint(dir),expected);
  run(0);
});

test('모든 기준을 같이 고쳐도 시트의 소유·순서와 문서 재연결, 변경 전후 실패를 구별한다',t=>{
  const item=catalog.find(row=>row.id==='SC-CSSOM-001');
  const extra='spec/internal/evidence/c29-stylesheet-list-2026-12-30';
  const script='tools/css-reference/cssom-sheets/verify.mjs';
  assert.ok(item.paths.includes(extra));
  assert.deepEqual(item.commands.filter(([file])=>file===script),[[script,extra]]);
  const dir=workspace(t);
  cpSync(join(root,extra),dir,{recursive:true});
  const expected=fingerprint(dir);
  assert.equal(expected.files,215);
  const run=code=>{
    const result=spawnSync(process.execPath,[script,dir],{cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(result.error);
    assert.equal(result.status,code,result.stderr);
    if(code)assert.match(result.stderr,/AssertionError/);
  };
  run(0);
  // 모든 배율과 번들러의 비교 기준이 같은 방식으로 바뀌어도 잘못된 기대값을 검출해야 한다.
  for(const [label,wrong] of [['소유',false],['복원','96px'],['선택자',false]]){
    const saved=new Map();
    for(const key of ['before/vite','vite','rspack']){
      for(const file of ['chrome','chrome-2.625','chrome-3']){
        const path=join(dir,key,file+'.json');
        const raw=readFileSync(path);
        saved.set(path,raw);
        const data=JSON.parse(raw);
        data.checks.find(row=>row[0]===label)[1]=wrong;
        writeFileSync(path,JSON.stringify(data));
      }
    }
    run(1);
    for(const [path,raw] of saved)writeFileSync(path,raw);
  }
  for(const [name,change] of [
    ['before/vite/android-run2.json',data=>{data.length=0;}],
    ['before/vite/ios-build.json',data=>{data.input='0'.repeat(64);}],
    ['native.json',data=>{data.rows[17][1]=true;}],
    ['native.json',data=>{data.ios.log='검사 통과 1';}],
    ['native.json',data=>{data.source='0'.repeat(64);}],
    ['native-before.json',data=>{data.android.log='검사 통과 1';}],
    ['native-before.json',data=>{data.input='1'.repeat(64);}],
    ['payload.json',data=>{data.rspack.ios['shell.html']='1'.repeat(64);}],
  ]){
    const file=join(dir,name);
    const raw=readFileSync(file);
    const data=JSON.parse(raw);
    change(data);
    writeFileSync(file,JSON.stringify(data));
    run(1);
    writeFileSync(file,raw);
  }
  assert.deepEqual(fingerprint(dir),expected);
  run(0);
});

function checkRuleEvidence(t,extra,script,total,mutations){
  checkAppEvidence(t,'SC-CSSOM-001',extra,script,total,mutations);
}

function checkAppEvidence(t,id,extra,script,total,mutations,options=[]){
  const item=catalog.find(row=>row.id===id);
  assert.ok(item.paths.includes(extra));
  assert.deepEqual(item.commands.filter(([file])=>file===script),[[script,extra]]);
  const dir=workspace(t);
  cpSync(join(root,extra),dir,{recursive:true});
  const original=fingerprint(dir);
  assert.equal(original.files,total);
  function run(code,args=options){
    const result=spawnSync(process.execPath,[script,dir,...args],{cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(result.error);
    assert.equal(result.status,code,result.stderr);
    if(code)assert.match(result.stderr,/AssertionError/);
  }
  if(options.length)run(1,[]);
  run(0);
  for(const [files,change] of mutations){
    const saved=new Map();
    for(const file of files){
      const target=join(dir,file),bytes=readFileSync(target);
      saved.set(target,bytes);
      const data=JSON.parse(bytes);
      change(data);
      writeFileSync(target,JSON.stringify(data));
    }
    run(1);
    for(const [target,bytes] of saved)writeFileSync(target,bytes);
  }
  assert.deepEqual(fingerprint(dir),original);
  run(0);
}

test('규칙 편집의 너비와 예외, 삭제한 규칙의 소유, 수정 전 실패와 시트 재검사를 각각 확인한다',t=>{
  const extra='spec/internal/evidence/c29-rule-edit-2026-12-30';
  const script='tools/css-reference/cssom-sheets/verify-edit.mjs';
  const references=['before/vite','vite','rspack'].flatMap(prefix=>
    ['chrome','chrome-2.625','chrome-3'].map(file=>prefix+'/'+file+'.json'));
  checkRuleEvidence(t,extra,script,265,[
    [references,d=>{d.checks.find(row=>row[0]==='삭제 뒤')[1]='93px';}],
    [references,d=>{d.checks.find(row=>row[0]==='예외')[1]=null;}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='과거 규칙')[1]=true;}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='이름공간 삽입 거절')[2]=null;}],
    [['native-before.json'],d=>{d.ios.log='검사 통과 1';}],
    [['native-list.json'],d=>{d.android.log='검사 통과 1';}],
    [['native-reentry.json'],d=>{d.rows[0][1]=false;}],
    [['before/vite/android-run1.json'],d=>{d.length=0;}],
    [['payload.json'],d=>{d.vite.android['app.js']='a'.repeat(64);}],
  ]);
});

test('규칙 선언의 동일성, 선택자 적용, 초기 순서와 중첩 보존 및 과거 문서 재검사를 확인한다',t=>{
  const extra='spec/internal/evidence/c29-rule-declaration-2026-12-30';
  const script='tools/css-reference/cssom-sheets/verify-declaration.mjs';
  const references=['before/vite','vite','rspack'].flatMap(prefix=>
    ['chrome','chrome-2.625','chrome-3'].map(file=>prefix+'/'+file+'.json'));
  checkRuleEvidence(t,extra,script,271,[
    [references,d=>{d.checks.find(row=>row[0]==='대상 해제')[1]='82px';}],
    [references,d=>{d.checks.find(row=>row[0]==='우선 적용')[1]='96px';}],
    [references,d=>{d.checks.find(row=>row[0]==='삭제 뒤')[1]=false;}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='변환 중 교체')[1]=true;}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='미등록 접두어')[1]='y|b';}],
    [['native-edges.json'],d=>{d.rows.find(row=>row[0]==='초기 중요도')[3]='height';}],
    [['native-edges.json'],d=>{d.rows.find(row=>row[0]==='부모 비움')[2]='h2 { }';}],
    [['native-before.json'],d=>{d.android.log='검사 통과 1';}],
    [['native-list.json'],d=>{d.input='0'.repeat(64);}],
    [['native-edit.json'],d=>{d.ios.log='검사 통과 1';}],
    [['native-reentry.json'],d=>{d.source='0'.repeat(64);}],
    [['payload.json'],d=>{d.rspack.ios['shell.html']='0'.repeat(64);}],
  ]);
});


test('중첩 규칙의 소유 관계와 두 단계 너비, 분리 후 변경과 그룹 문법을 확인한다',t=>{
  const extra='spec/internal/evidence/c29-nested-rules-2026-12-30';
  const script='tools/css-reference/cssom-sheets/verify-nested.mjs';
  const references=['before/vite','vite','rspack'].flatMap(prefix=>
    ['chrome','chrome-2.625','chrome-3'].map(file=>prefix+'/'+file+'.json'));
  checkRuleEvidence(t,extra,script,321,[
    [references,d=>{d.checks.find(row=>row[0]==='두 단계')[1]='73px';}],
    [references,d=>{d.checks.find(row=>row[0]==='손자 변경')[1]='57px';}],
    [references,d=>{d.checks.find(row=>row[0]==='분리 뒤')[1]='41px';}],
    [references,d=>{d.checks.find(row=>row[0]==='삭제')[2]=false;}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='계층')[1]=null;}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='전파')[3]=false;}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='부모 삭제')[3]=true;}],
    [['native-edges.json'],d=>{d.rows.find(row=>row[0]==='그룹 종류')[1]=false;}],
    [['native-edges.json'],d=>{d.rows.find(row=>row[0]==='문자열')[1]='[title="&"]';}],
    [['native-before.json'],d=>{d.ios.log='검사 통과 1';}],
    [['native-declaration.json'],d=>{d.input='0'.repeat(64);}],
    [['native-declaration-edges.json'],d=>{d.android.log='검사 통과 1';}],
    [['native-list.json'],d=>{d.source='0'.repeat(64);}],
    [['native-edit.json'],d=>{d.rows[0][1]=false;}],
    [['native-reentry.json'],d=>{d.ios.version='99';}],
    [['payload.json'],d=>{d.vite.android['app.js']='0'.repeat(64);}],
  ]);
});

test('생성 시트의 교체와 연결 순서, 매체 조건 및 용량 거절을 확인한다',t=>{
  const extra='spec/internal/evidence/c29-constructed-sheets-2026-12-31';
  const script='tools/css-reference/cssom-sheets/verify-constructed.mjs';
  const references=['before/vite','vite','rspack'].flatMap(prefix=>
    ['chrome','chrome-2.625','chrome-3'].map(file=>prefix+'/'+file+'.json'));
  checkRuleEvidence(t,extra,script,372,[
    [references,d=>{d.checks.find(row=>row[0]==='연결 전')[1]='88px';}],
    [references,d=>{d.checks.find(row=>row[0]==='역순')[1]='61px';}],
    [references,d=>{d.checks.find(row=>row[0]==='중복 정지')[1]='61px';}],
    [references,d=>{d.checks.find(row=>row[0]==='중첩 수정')[1]='71px';}],
    [references,d=>{d.checks.find(row=>row[0]==='인쇄')[1]='54px';}],
    [references,d=>{d.checks.find(row=>row[0]==='비동기 복원')[2]=1;}],
    [references,d=>{d.checks.find(row=>row[0]==='요소 시트')[1]='호출';}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='이전 참조')[1]=true;}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='가져오기 위치')[1]=['HierarchyRequestError',3];}],
    [['native-adoption.json'],d=>{d.rows.find(row=>row[0]==='적용 실패')[2]='acb';}],
    [['native-adoption.json'],d=>{d.rows.find(row=>row[0]==='변환 실패')[2]='';}],
    [['native-adoption.json'],d=>{d.input='1'.repeat(64);}],
    [['native-media.json'],d=>{d.rows.find(row=>row[0]==='그룹 대입')[1]='screen';}],
    [['native-media.json'],d=>{d.rows.find(row=>row[0]==='삭제')[2]='screen';}],
    [['native-before.json'],d=>{d.android.log='검사 통과 1';}],
    [['native-nested.json'],d=>{d.source='0'.repeat(64);}],
    [['native-nested-edges.json'],d=>{d.ios.log='검사 통과 1';}],
    [['native-reentry.json'],d=>{d.rows=[];}],
    [['before/vite/ios-run2.json'],d=>{d.length=0;}],
    [['payload.json'],d=>{d.rspack.android['app.js']='0'.repeat(64);}],
  ]);
});

test('요소 시트에서 속성과 매체 목록의 독립성, 적용 조건과 소유권을 검사한다',t=>{
  const extra='spec/internal/evidence/c29-element-media-2026-12-31';
  const script='tools/css-reference/cssom-sheets/verify-element-media.mjs';
  const references=['before/vite','vite','rspack'].flatMap(prefix=>
    ['chrome','chrome-2.625','chrome-3'].map(file=>prefix+'/'+file+'.json'));
  checkRuleEvidence(t,extra,script,418,[
    [references,d=>{d.checks.find(row=>row[0]==='인쇄')[1]='128px';}],
    [references,d=>{d.checks.find(row=>row[0]==='화면 복원')[1]='76px';}],
    [references,d=>{d.checks.find(row=>row[0]==='넓은 화면')[2]='screen';}],
    [references,d=>{d.checks.find(row=>row[0]==='좁은 화면')[3]=false;}],
    [references,d=>{d.checks.find(row=>row[0]==='조건 오류')[1]='96px';}],
    [references,d=>{d.checks.find(row=>row[0]==='인쇄 중 편집')[5]=false;}],
    [references,d=>{d.checks.find(row=>row[0]==='비활성 중 변경')[6]=false;}],
    [references,d=>{d.checks.find(row=>row[0]==='정리')[7]=false;}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='시트 대입')[1]='screen';}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='같은 속성')[3]='screen';}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='없는 속성 제거')[3]='';}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='이전 목록')[2]='all';}],
    [['native-edges.json'],d=>{d.rows.find(row=>row[0]==='복제')[4]='print';}],
    [['native-edges.json'],d=>{d.rows.find(row=>row[0]==='예외')[2]='print';}],
    [['native-edges.json'],d=>{d.rows.find(row=>row[0]==='교체 중 편집')[4]='all';}],
    [['native-before.json'],d=>{d.ios.log='검사 통과 1';}],
    [['native-constructed.json'],d=>{d.input='0'.repeat(64);}],
    [['native-adoption.json'],d=>{d.android.log='검사 통과 1';}],
    [['native-media.json'],d=>{d.source='0'.repeat(64);}],
    [['before/vite/android-run1.json'],d=>{d.length=0;}],
    [['payload.json'],d=>{d.rspack.ios['shell.html']='0'.repeat(64);}],
  ]);
});

test('그룹 규칙에서 이름과 원래 질의, 범위 경계와 실제 크기 변경을 따로 확인한다',t=>{
  const extra='spec/internal/evidence/c29-group-fields-2026-12-31';
  const script='tools/css-reference/cssom-sheets/verify-group-fields.mjs';
  const references=['before/vite','vite','rspack'].flatMap(prefix=>
    ['chrome','chrome-2.625','chrome-3'].map(file=>prefix+'/'+file+'.json'));
  checkRuleEvidence(t,extra,script,330,[
    [references,d=>{d.checks.find(row=>row[0]==='조건')[2]='';}],
    [references,d=>{d.checks.find(row=>row[0]==='범위 자식')[2]=null;}],
    [references,d=>{d.checks.find(row=>row[0]==='연결')[1]='128px';}],
    [references,d=>{d.checks.find(row=>row[0]==='기록 편집')[3]='other (max-width: 1px)';}],
    [references,d=>{d.checks.find(row=>row[0]==='축소')[1]='63px';}],
    [references,d=>{d.checks.find(row=>row[0]==='확대')[3]=false;}],
    [references,d=>{d.checks.find(row=>row[0]==='클래스 변경')[1]='63px';}],
    [references,d=>{d.checks.find(row=>row[0]==='이전 컨테이너')[3]=false;}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='이스케이프')[2]='c)ard';}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='여러 조건')[4].reverse();}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='생략')[1]='';}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='양쪽')[1]='.a';}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='목록')[3]=false;}],
    [['native.json'],d=>{d.rows.find(row=>row[0]==='conditions')[4]='function';}],
    [['native-edges.json'],d=>{d.rows.find(row=>row[0]==='실패')[3]=2;}],
    [['native-edges.json'],d=>{d.rows.find(row=>row[0]==='conditionText')[1]='';}],
    [['native-edges.json'],d=>{d.rows.find(row=>row[0]==='분리')[4]='sheet';}],
    [['native-before.json'],d=>{d.android.log='검사 통과 1';}],
    [['native-container.json'],d=>{d.rows.find(row=>row[0]==='확대')[2]='';}],
    [['native-container.json'],d=>{d.rows.find(row=>row[0]==='인라인 편집')[5]='';}],
    [['native-container-before.json'],d=>{d.ios.log='검사 통과 1';}],
    [['native-element-media.json'],d=>{d.input='0'.repeat(64);}],
    [['native-nested.json'],d=>{d.ios.log='검사 통과 1';}],
    [['before/vite/ios-run2.json'],d=>{d.length=0;}],
    [['payload.json'],d=>{d.vite.android['app.js']='0'.repeat(64);}],
  ]);
});

test('이미지 원본과 내용 크기, 원본 교체, 초기 렌더러와 조회 실패를 구별한다',t=>{
  const dir='spec/internal/evidence/r01-image-dimensions-2026-12-31';
  const script='packages/cli/scripts/dom/verify-image-dimensions.mjs';
  const files=['before/vite','vite','rspack'].flatMap(prefix=>
    ['chrome','chrome-2.625','chrome-3'].map(f=>prefix+'/'+f+'.json'));
  const change=(key,index,value)=>[files,d=>{d.checks.find(r=>r[0]===key)[index]=value;}];
  checkAppEvidence(t,'SC-HTML-001',dir,script,294,[
    change('생성',4,false),change('이름공간',2,true),change('width',4,'undefined'),
    change('공백',1,0),change('뒤 문자',1,2000),change('범위 초과',1,4294967295),
    change('감기',1,0),change('상한',2,'2147483648'),change('오류',2,'RangeError'),
    change('변환',1,0),change('복제',5,'복제'),change('앱 읽기 전용',1,true),
    [files.filter(file=>file.endsWith('chrome-2.625.json')),d=>{d.checks.find(r=>r[0]==='초기')[5]=84;}],
    change('초기',2,30),change('초기',3,72),change('스타일 지정',1,60),
    change('너비 편집',1,48),change('스타일 해제',1,54),
    change('원본 교체',1,52),change('원본 교체',3,24),change('원본 복원',4,10),
    change('원본 복원',10,false),change('앱 복제',5,27),
    [['startup/android-build.json'],d=>{d.input='0'.repeat(64);}],
    [['startup/android-initial.json'],d=>{d[0].label='대기';}],
    [['before/vite/android-run1.json'],d=>{d.length=0;}],
    [['before/vite/ios-run2.json'],d=>{d.length=0;}],
    [['payload.json'],d=>{d.vite.ios['app.js']='0'.repeat(64);}],
  ]);
});

test('숨긴 이미지의 상자와 원본 크기를 구분하고 빈 상태의 교체와 복원을 확인한다',t=>{
  const dir='spec/internal/evidence/r01-image-boxes-2026-12-31';
  const script='packages/cli/scripts/dom/verify-image-boxes.mjs';
  const files=['before/vite','vite','rspack'].flatMap(prefix=>
    ['chrome','chrome-2.625','chrome-3'].map(f=>prefix+'/'+f+'.json'));
  const change=(key,index,value)=>[files,d=>{d.checks.find(r=>r[0]===key)[index]=value;}];
  checkAppEvidence(t,'SC-HTML-001',dir,script,172,[
    change('숨김',3,0),change('숨김',5,0),change('숨김',9,'visible'),
    change('너비 없음',2,0),change('높이 없음',1,0),change('빈 상자',4,0),
    change('빈 내용',1,22),change('빈 내용',7,0),change('숨긴 테두리',2,36),
    change('숨긴 채로 교체',3,24),change('숨긴 채로 교체',11,false),
    change('다시 표시',9,'hidden'),change('두 번째 빈 상자',4,16),
    change('빈 상태에서 복원',3,10),change('복원',2,0),
    [['first/android-run1.json'],d=>{d.length=0;}],
    [['first/android-build.json'],d=>{d.device.scale=1;}],
    [['before/vite/android-run2.json'],d=>{d.length=0;}],
    [['before/vite/ios-run1.json'],d=>{d.length=0;}],
    [['payload.json'],d=>{d.rspack.android['shell.html']='0'.repeat(64);}],
  ]);
});

test('Android 화면 연결 기록의 불일치와 읽기 오류를 구별하고 정상 종료 경로로 거절한다',t=>{
  const dir=workspace(t);
  const path=join(dir,'vite/home/home.json');
  const source='spec/internal/evidence/s11-android-attach-2026-12-31';
  const script='packages/cli/scripts/lifecycle/attach/verify.mjs';
  cpSync(join(root,source),dir,{recursive:true});
  const raw=readFileSync(path);
  // 감시자는 예외의 기본 동작이나 종료 값을 바꾸지 않는다.
  const probe="process.on('uncaughtExceptionMonitor',()=>console.error('UNCAUGHT_ATTACH'))";
  function run(){
    const child=spawnSync(process.execPath,['--import','data:text/javascript,'+encodeURIComponent(probe),
      script,dir,'--recorded'],{cwd:root,encoding:'utf8',timeout:30000});
    assert.ifError(child.error);
    assert.equal(child.signal,null);
    assert.equal(child.status,1,child.stderr);
    assert.equal(child.stdout,'');
    return child.stderr;
  }
  const data=JSON.parse(raw);
  data.steps[1].point[0]++;
  writeFileSync(path,JSON.stringify(data));
  const mismatch=run();
  assert.match(mismatch,/AssertionError/);
  assert.doesNotMatch(mismatch,/UNCAUGHT_ATTACH/);
  writeFileSync(path,'{');
  const broken=run();
  assert.match(broken,/SyntaxError/);
  assert.match(broken,/UNCAUGHT_ATTACH/);
  rmSync(path);
  const missing=run();
  assert.match(missing,/ENOENT/);
  assert.match(missing,/UNCAUGHT_ATTACH/);
});

test('Android 표면 연결 요청과 응답, 분리 후 보류와 한 번만 전달한 결과를 대조한다',t=>{
  const extra='spec/internal/evidence/s11-android-attach-2026-12-31';
  const before='before/run.json',vite='vite/run.json',rspack='rspack/run.json',home='vite/home/home.json';
  checkAppEvidence(t,'SC-LIFE-001',extra,'packages/cli/scripts/lifecycle/attach/verify.mjs',14,[
    [['before/initial.json'],r=>{r.runs[1].steps[4].revision++;}],
    [[before],r=>{r.runs[1].steps[4].revision--;}],
    [[before],r=>{r.runs[2].steps[4].attached=false;}],
    [[before],r=>{r.runs[3].steps[3].filePending=true;}],
    [[before],r=>{r.runs[4].steps[4].camera=2;}],
    [[vite],r=>{r.target.dex=r.test.dex;}],
    [[vite],r=>{r.inputs['../../../native/SpinonActivity.java']='0'.repeat(64);}],
    [[rspack],r=>{r.inputs['../../../native/android.cc']='0'.repeat(64);}],
    [[vite],r=>{r.runs[0].steps[3].attached=true;}],
    [[vite],r=>{r.runs[1].errors=[];}],
    [[rspack],r=>{r.runs[1].steps[4].elements=1;}],
    [[vite,rspack],r=>{r.runs[2].steps[3].frames=2;}],
    [[vite,rspack],r=>{r.runs[2].steps[4].attached=true;}],
    [[vite],r=>{r.runs[2].steps[5].name='1 FCFC';}],
    [[rspack],r=>{r.runs[3].steps[4].file=false;}],
    [[vite],r=>{r.runs[4].steps[4].camera=0;}],
    [[vite],r=>{r.runs[4].steps[6].ready=true;}],
    [[rspack],r=>{r.runs[0].steps[8].node++;}],
    [[home],r=>{r.ui='0'.repeat(64);}],
    [[home],r=>{r.steps[1].point[0]++;}],
    [[home],r=>{r.steps[2].focused=true;}],
    [[home],r=>{r.steps[3].processId='0';}],
    [[home],r=>{r.steps[3].button.label='0 -';}],
    [[home],r=>{r.steps[4].png=r.steps[1].png;}],
  ],['--recorded']);
});

test('Android의 묶음 이동 이력과 대기 취소 및 새 접촉의 제출을 구별한다',t=>{
  const path='vite/path/run.json',queue='rspack/queue/run.json';
  const extra='spec/internal/evidence/s08-android-batched-motion-2026-12-31';
  checkAppEvidence(t,'SC-INPUT-001',extra,'packages/cli/scripts/burst/motion/verify.mjs',76,[
    [[path],r=>{r.sources['controls.rs']='0'.repeat(64);}],
    [[path],r=>{r.sources['../../../native/SpinonActivity.java']='0'.repeat(64);}],
    [['vite/pan/run.json'],r=>{r.hostSources['SpinonActivity.java']='0'.repeat(64);}],
    [['before/path/run.json'],r=>{r.steps[3].labels=['결과 2'];}],
    [['before/queue/run.json'],r=>{r.steps[3].trace[3][0][3]=-8;}],
    [[path],r=>{r.steps[2].gesture.events[1].samples[1][0]--;}],
    [[path],r=>{r.steps[5].gesture.events[1].samples[1][1]=0;}],
    [[path],r=>{r.steps[6].gesture.events[1].samples.splice(2,1);}],
    [[path],r=>{r.steps[7].gesture.events.pop();}],
    [[path],r=>{r.steps[4].ui.attempts++;}],
    [[path],r=>{r.steps[3].trace[1]=true;}],
    [[path],r=>{r.steps[3].png=r.steps[1].png;}],
    [[queue],r=>{r.steps[2].gesture.events[2].cancelled=false;}],
    [[queue],r=>{r.steps[3].gesture.events[5].after[3]=1;}],
    [[queue],r=>{r.steps[4].gesture.events[5].from='os';}],
    [[queue],r=>{r.steps[5].ui.taken++;}],
    [[queue],r=>{r.steps[6].trace[2].at(-2)[8]++;}],
    [[queue],r=>{r.steps[6].scene.scheduler.commands.presented.accepted--;}],
    [[queue],r=>{r.published.at(-1)[3]++;}],
    [['vite/pan/run.json'],r=>{r.steps[1].ui.direct++;}],
    [['rspack/cancel/run.json'],r=>{r.steps[2].scene.sceneKey.style=0;}],
    [[queue],r=>{r.sources['../../../native/SpinonActivity.java']='0'.repeat(64);}],
    [['isolation.json'],r=>{r.product.apk.found.push('spinon-motion.json');}],
    [['isolation.json'],r=>{r.cancel.apk.found.pop();}],
  ],['--recorded']);
});

test('iOS의 추가 종료 뒤 대기 순서와 UIKit 취소, 이동 및 다음 탭을 구별한다',t=>{
  const queue='vite/queue/run.json',cancel='rspack/cancel/run.json';
  const extra='spec/internal/evidence/s08-ios-pending-taps-2026-12-31';
  checkAppEvidence(t,'SC-INPUT-001',extra,'packages/cli/scripts/burst/ios-pending/verify.mjs',61,[
    [['before/queue/run.json'],r=>{r.steps[2].ui.cleared=0;}],
    [['before/queue/run.json'],r=>{r.steps[2].labels=['결과 ABABCD'];}],
    [[queue],r=>{r.steps[2].points.reverse();}],
    [[queue],r=>{r.steps[2].gesture.events[9][2][3]=0;}],
    [[queue],r=>{r.steps[2].gesture.events[15][0]='tap';}],
    [[queue],r=>{r.steps[2].ui.peak=2;}],
    [[queue],r=>{r.steps[2].ui.taken--;}],
    [[queue],r=>{r.steps[2].trace[2][6][2]++;}],
    [[queue],r=>{r.steps[2].trace[2][7][8]=16;}],
    [[queue],r=>{r.steps[2].scene.scheduler.commands.presented.removed--;}],
    [[queue],r=>{r.steps[3].png=r.steps[2].png;}],
    [[queue],r=>{r.steps[3].scene.sceneKey.style++;}],
    [[cancel],r=>{r.steps[1].gesture.events[7][2][3]=1;}],
    [[cancel],r=>{r.steps[2].gesture.events[16][2][3]=1;}],
    [[cancel],r=>{r.steps[2].gesture.events[17][0]='tap';}],
    [[cancel],r=>{r.steps[2].ui.unavailable--;}],
    [[cancel],r=>{r.steps[3].gesture.pid='0';}],
    [[cancel],r=>{r.published.at(-1)[3]++;}],
    [[queue],r=>{r.sources['controls.rs']='0'.repeat(64);}],
    [['rspack/repeat-pan/run.json'],r=>{r.hostSources['ios.mm']='0'.repeat(64);}],
    [[cancel],r=>{r.sources['../../../native/ios.mm']='0'.repeat(64);}],
    [['rspack/original-pan/run.json'],r=>{r.steps[2].scene.sceneKey.document--;}],
    [['rspack/repeat-pan/run.json'],r=>{r.steps[2].frames.trace[2].pop();}],
    [['isolation.json'],r=>{r[0].executable.found.push('spinon-pending.json');}],
    [['isolation.json'],r=>{r[3].executable.found.pop();}],
  ],['--recorded']);
});
