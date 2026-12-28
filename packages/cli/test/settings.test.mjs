import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync,rmSync,writeFileSync,readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { projectInfo } from '../src/common.mjs';
import { addSettings,settingsPage } from '../src/settings.mjs';
import { compile } from '../src/bundle.mjs';
import { buildWebChunks } from '../src/graph.mjs';
import { digest } from '../src/graph-files.mjs';

function sample(t) {
  const dir=mkdtempSync(join(tmpdir(),'spinon-settings-'));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const config=opts=>{
    writeFileSync(join(dir,'spinon.json'),JSON.stringify({schemaVersion:1,entry:'App.jsx',...opts}));
    return projectInfo(dir);
  };
  writeFileSync(join(dir,'App.jsx'),'export default function App(){return <button>OK</button>}');
  return {dir,config};
}

test('설정은 문서 앱에 명시한 고정 ID 하나로만 요청한다',t=>{
  const {dir,config}=sample(t);
  const renderer='document';
  assert.equal(config({renderer}).storageId,undefined);
  assert.throws(()=>config({storageId:'a'}),{code:'PROJECT'});
  for (const id of [true,null,1,'../key','User','2','a/b','a?b','x'.repeat(65),'한글','x\n','a</script>']) {
    assert.throws(()=>config({renderer,storageId:id}),{code:'PROJECT'});
    assert.throws(()=>settingsPage('</head><body>',id),{code:'BUILD'});
  }
  for (const framework of ['vue','svelte']) {
    const entry='App.'+framework;
    writeFileSync(join(dir,entry),'');
    const result=config({renderer,framework,entry,storageId:'user-1_demo',networkOrigin:'https://example.org'});
    assert.equal(result.storageId,'user-1_demo');
    assert.equal(result.origin,'https://example.org');
  }
});

for (const bundler of ['vite','rspack']) {
  test(bundler+' 웹의 HTML에만 저장소를 설치하고 단일 번들과 모듈 보고서에 실제 해시를 적는다',async t=>{
    const {dir}=sample(t);
    const bundle=await compile(dir,'web','production',bundler,false,'document');
    assert.ok(!bundle.html.includes('spinonStorage'));
    const code=bundle.code;
    addSettings(bundle,'prefs');
    assert.equal(bundle.code,code);
    assert.equal(bundle.report.files.find(f=>f.name==='index.html').sha256,digest(bundle.html));
    const out=join(dir,'out');
    const graph=await buildWebChunks(dir,out,bundler,'prefs');
    const page=readFileSync(join(out,'index.html'),'utf8');
    assert.ok(page.includes('spinonStorage') && page.includes('type="module"'));
    assert.equal(graph.files.find(f=>f.name==='index.html').sha256,digest(page));
  });
}

test('수신 스킴은 문서 앱이 명시한 경우에만 빌드에 제공한다',t=>{
  const {config}=sample(t);
  const renderer='document', linkScheme='spinon-preview1';
  assert.equal(config({renderer}).linkScheme,undefined);
  assert.equal(config({renderer,linkScheme}).linkScheme,linkScheme);
  assert.throws(()=>config({linkScheme}),{code:'PROJECT'});
  for(const value of ['','spinon-','spinon-2','spinon-A','spinon-'+'a'.repeat(41),'file','https','spinon-a.b',
    'spinon-a&b','spinon-a"','spinon-a\n','spinon-a://app/',true,{},null]){
    assert.throws(()=>config({renderer,linkScheme:value}),{code:'PROJECT'});
  }
});

test('외부 링크의 쿼리와 해시는 정확한 등록값으로 보존하고 설정하지 않으면 비활성화한다',t=>{
  const {config}=sample(t);
  const renderer='document',one='https://example.org/a?q=1#top';
  const externalLinks=[one,'http://127.0.0.1:1234/test','https://example.org/a?q=2#top'];
  assert.equal(config({renderer}).external,undefined);
  assert.deepEqual(config({renderer,externalLinks}).external,externalLinks);
  assert.throws(()=>config({externalLinks}),{code:'PROJECT'});
  for(const value of [null,{},[],one,[one,one],Array.from({length:33},(_,i)=>one+i),
    ...['http://example.org/link','https://user@host/','https://e.com','file:///x','javascript:go()',
      'https://a:443/','https://a/a/../b','https://a/%00','https://a/%Q','https://a/한','https://a/?q="',
      'http://127.0.0.1:0/','http://localhost:3000/','http://127.0.0.1/','//evil','/local',
      'https://a/'+'a'.repeat(2040),1,{}].map(v=>[v])]){
    assert.throws(()=>config({renderer,externalLinks:value}),{code:'PROJECT'});
  }
});
