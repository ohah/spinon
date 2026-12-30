import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../../src/graph-files.mjs';
import {build,matrix} from '../terminal/build.mjs';
import {buttonHash,rebuildTerminal} from '../links/archive.mjs';
import {timeline} from './frames.mjs';
import {tests} from './targets.mjs';
import {analyze} from './analyze.mjs';

const [root,flag]=process.argv.slice(2);
assert.ok(root&&(!flag||flag==='--json'));
const load=name=>JSON.parse(readFileSync(join(root,name)));
// 묶음 전체에 같은 빌더를 적용한다. 새로 수집한 자료는 현재 소스로 검증한다.
const rebuild=load('vite-react-default.json').handler===buttonHash?rebuildTerminal:build;
const files=['pilot.json','sources.json','result.json'];
const report={};
const pages=new Set();
let baseline;
for(const row of matrix.filter(r=>r.mode!=='original')){
  const name=[row.bundler,row.framework,row.mode].join('-');
  files.push(name+'.json');
  const {sessions,...info}=load(name+'.json');
  assert.deepEqual(info,{...await rebuild(row),product:'Chrome/159.0.8154.113',
    browserHash:'e0c92936cb30387f11e6e008f8b488c32fdc806ca8b322ad3860b0c6eec2c468'});
  if(name==='vite-react-default')baseline=info;
  assert.deepEqual(sessions.map(s=>s.test),tests);
  report[name]=sessions.map(session=>{
    assert.ok(!pages.has(session.loaderId),'이전 문서 재사용');
    pages.add(session.loaderId);
    return analyze(session,row.mode);
  });
}

const runs=Object.values(report).flat();
const inputs=runs.flatMap(r=>r.inputs);
const scenes=runs.flatMap(r=>r.scenes);
const clicks=runs.flatMap(r=>r.click?[r.click]:[]);
const result={summary:{
  sessions:runs.length,scenes:scenes.length,matching:scenes.filter(s=>s.start===s.presented).length,
  inputs:inputs.length,timing:inputs.filter(x=>x.timing).length,
  ...Object.fromEntries(['exact','different','intervening'].map(key=>[key,inputs.filter(x=>x.status===key).length])),
  clicks:clicks.length,after:clicks.filter(x=>x.after).length,changes:clicks.filter(x=>x.changed).length
},report};

if(flag==='--json'){
  console.log(JSON.stringify(result,null,2));
}else{
  const sources=['capture.mjs','scenarios.mjs','../terminal/build.mjs',
    '../../../../../tools/css-reference/chromium-session.mjs'];
  assert.deepEqual(load('sources.json'),Object.fromEntries(sources.map(k=>
    [k,digest(readFileSync(new URL(k,import.meta.url)))])));
  assert.deepEqual(readdirSync(root).filter(n=>n!=='README.md').sort(),files.sort());
  const {sessions,...info}=load('pilot.json');
  assert.deepEqual(info,baseline);
  assert.deepEqual(sessions.map(s=>s.test),tests);
  const t=timeline(sessions[0]);
  const before=t.presented(t.mark('scene.3'));
  assert.equal(before.sequence,50);
  const sent=t.mark('send.3').ts;
  assert.deepEqual(t.intervening(before,sent),{draws:[53],signals:[53]});
  assert.throws(()=>t.unchanged(before,sent),/중간에 추가 그리기/);
  assert.deepEqual(result.summary,{sessions:48,scenes:184,matching:167,inputs:144,timing:136,
    exact:133,different:8,intervening:3,clicks:24,after:18,changes:10});
  assert.deepEqual(result,load('result.json'));
  console.log('웹 입력 144건 중 순번 일치 133건, 불일치 8건, 추가 그리기 3건. 클릭 종료와 표시 24건 확인');
}
