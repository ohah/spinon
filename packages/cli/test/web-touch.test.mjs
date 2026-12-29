import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {cpSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';
import {projectInfo} from '../src/common.mjs';
import {compile} from '../src/bundle.mjs';
import {devCompiler} from '../src/refresh.mjs';

const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
function setup(t){
  const root=mkdtempSync(join(tmpdir(),'spinon-button-'));
  t.after(()=>rmSync(root,{recursive:true,force:true}));
  const app=join(root,'app');
  cpSync(new URL('../examples/document',import.meta.url),app,{recursive:true});
  const configure=options=>writeFileSync(join(app,'spinon.json'),JSON.stringify({schemaVersion:1,entry:'App.jsx',...options}));
  return {root,app,configure};
}

test('웹 터치 옵션은 문서 앱과 명시한 문자열만 받는다',t=>{
  const {app,configure}=setup(t);
  for(const webButtonTaps of ['browser','same-button',false,null,{},['browser'],'',1,'Browser']){
    configure({webButtonTaps});
    assert.throws(()=>projectInfo(app),{code:'PROJECT'});
    configure({renderer:'document',webButtonTaps});
    if(webButtonTaps==='browser'||webButtonTaps==='same-button')
      assert.equal(projectInfo(app).webButtonTaps,webButtonTaps);
    else assert.throws(()=>projectInfo(app),{code:'PROJECT'});
  }
});

for(const bundler of ['vite','rspack']){
  test(bundler+' 웹 청크와 분석 출력에만 설정대로 시작 모듈이 들어간다',t=>{
    const {app,root,configure}=setup(t);
    let seq=0;
    for(const [command,platform,renderer,webButtonTaps,want] of [
      ['build','web','document',undefined,true],
      ['build','web','document','browser',false],
      ['analyze','web','document',undefined,true],
      ['analyze','web','document','browser',false],
      ['analyze','android','document','same-button',false],
      ['analyze','ios','document','same-button',false],
      ['analyze','web',undefined,undefined,false],
    ]){
      configure({renderer,webButtonTaps});
      const out=join(root,String(seq++));
      const {data}=JSON.parse(execFileSync(process.execPath,[cli,command,'--project',app,'--out',out,
        '--bundler',bundler,'--platform',platform,...(command==='build'?['--chunks']:[]),'--json']));
      const map=JSON.parse(readFileSync(join(out,'app.js.map')));
      assert.equal(data.platform,platform);
      assert.equal(map.sources.filter(s=>s==='spinon/web-touch.mjs').length,Number(want));
    }
  });

  test(bundler+' 개발용 컴포넌트를 교체해도 터치 보호는 최초 호스트에서만 설치한다',async t=>{
    const {app}=setup(t);
    const entry=join(app,'App.jsx');
    const write=label=>writeFileSync(entry,"export default function App(){return <button>"+label+"</button>}");
    write('시작');
    const build=devCompiler(compile,app,'web',bundler,'document','same-button');
    const first=await build();
    write('교체');
    const next=await build();
    assert.ok(first.refresh&&next.refresh);
    assert.equal(first.refresh.key,next.refresh.key);
    for(const {code,refresh} of [first,next]){
      assert.match(code,/guardButtonTaps/);
      assert.doesNotMatch(refresh.patch,/guardButtonTaps/);
    }
  });
}
