import test from 'node:test';
import assert from 'node:assert/strict';
import {mkdtempSync,writeFileSync,symlinkSync,rmSync} from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {checkCss} from '../src/check-css.mjs';

function fixture(t){
  const folder=mkdtempSync(join(tmpdir(),'spinon-check-css-'));
  t.after(()=>rmSync(folder,{recursive:true,force:true}));
  const file=join(folder,'input.css');
  const run=(css,options={})=>{
    writeFileSync(file,css);
    return checkCss({file,platform:'android',profile:'RuntimeBlockPositioningV1',...options});
  };
  return {folder,file,run};
}
test('지원하지 않는 위치 값은 원본 위치에만 보고하고 웹과 루트 HTML의 기본값을 보존한다',t=>{
  const {run}=fixture(t);
  const css='/* position: sticky; */\r\n.x {\r\n  --position: sticky; content: "position:sticky";\r\n  POSITION: STICKY !important;\r\n}';
  assert.throws(()=>run(css),e=>{
    assert.equal(e.code,'BUILD');
    const {file,diagnostics,positions}=e.details;
    assert.equal(file,'input.css');
    assert.equal(positions,1);
    assert.equal(diagnostics.length,1);
    const d=diagnostics[0];
    assert.deepEqual([d.id,d.property,d.value,d.line,d.column],['CSS_POSITION_UNSUPPORTED','position','sticky',4,3]);
    return true;
  });
  for(const platform of ['web','ios','android']){
    const result=run(css,{platform,profile:undefined});
    assert.deepEqual(result.diagnostics,[]);
    assert.equal(result.profile,platform==='web'?'browser':'RuntimeRootHtmlTextPaintV1');
  }
  assert.throws(()=>run(css,{platform:'web'}),{code:'USAGE'});
  assert.throws(()=>run(css,{platform:undefined}),{code:'USAGE'});
});

test('잘못된 선택자·중첩·모호한 선언과 정적 키워드를 구별하고 진단 수를 제한한다',t=>{
  const {run}=fixture(t);
  for(const [css,id] of [
    ['.outer > {color:red}','CSS_SELECTOR'],['div {','CSS_SYNTAX'],
    ['div {position:var(--pos)}','CSS_POSITION_UNKNOWN'],['@import "./other.css";','CSS_STRUCTURE'],
    ['.a {.b {display:block}}','CSS_STRUCTURE'], ['display:block; .a {}','CSS_STRUCTURE'],
    ['posi\\74 ion:sticky;','CSS_PROPERTY']
  ])assert.throws(()=>run(css),error=>error.details.diagnostics[0].id===id);
  assert.equal(run('position:relative; /* position: sticky */ display:block').positions,1);
  assert.throws(()=>run('position:sticky;'.repeat(257)),e=>e.details.truncated&&e.details.diagnostics.length===256);
});

test('잘못된 파일과 링크, NUL 및 과대 입력을 거부한다',t=>{
  const {folder,file,run}=fixture(t);
  for(const bad of [Buffer.from([255]),'ab\0c',' '.repeat(1048577)])assert.throws(()=>run(bad),{code:'PROJECT'});
  const link=join(folder,'other.css');
  symlinkSync(file,link);
  for(const value of [folder,link,join(folder,'missing')])assert.throws(()=>checkCss({file:value,platform:'ios'}),{code:'PROJECT'});
});
