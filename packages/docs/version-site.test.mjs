import {staticSearchLinks,guardSearchKeys} from './search-hooks.mjs';
import assert from 'node:assert/strict';
import {mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {base,prepare,standalone,version} from './version-site.mjs';

test('빌드 출력은 새 폴더에만 만들며 기존 경로와 링크는 건드리지 않는다',t=>{
  const root=mkdtempSync(join(tmpdir(),'spinon-version-'));
  t.after(()=>rmSync(root,{recursive:true,force:true}));
  for(const args of [[],['--out'],['--out',''],['--out','  '],['--out','--version'],['--out',root,'x']]){
    assert.throws(()=>prepare(args),/docs:version/);
  }
  const out=join(root,'out');
  const existing=join(root,'other');
  const alias=join(root,'link');
  mkdirSync(existing);
  symlinkSync(existing,alias,'dir');
  writeFileSync(join(existing,'index.html'),'기존 자료');
  for(const path of [existing,alias,root])assert.throws(()=>prepare(['--out',path]),{code:'EEXIST'});
  assert.equal(readFileSync(join(alias,'index.html'),'utf8'),'기존 자료');
  assert.deepEqual(prepare(['--out',out]),{out,site:join(out,'spinon/versions/0.1.0-draft/')});
  assert.throws(()=>prepare(['--out',out]),{code:'EEXIST'});
});

test('독립 HTML의 로컬 링크만 버전 경로로 옮기고 상태 대장은 저장본을 읽는다',()=>{
  assert.equal(version,'0.1.0-draft');
  assert.equal(base,'/spinon/versions/0.1.0-draft/');
  const source=file=>readFileSync(new URL('../../spec/public/'+file,import.meta.url),'utf8');
  const name='roadmap.html';
  const raw=source(name);
  const frozen=standalone(name,raw);
  assert.match(raw,/api\.github\.com\/repos\/ohah\/spinon\/contents\/spec\/STATUS\.md/);
  assert.ok(frozen.includes("const statusUrl = './status.json?ref=0.1.0-draft'"));
  assert.ok(!frozen.includes('api.github.com/repos/ohah/spinon/contents/spec/STATUS.md'));
  assert.ok(frozen.includes('https://github.com/ohah/spinon/'));
  assert.doesNotMatch(frozen,/fonts\.(googleapis|gstatic)\.com/);
  assert.ok(frozen.includes('href="'+base+'icon.svg"'));
  assert.throws(()=>standalone(name,raw+raw),/로드맵/);
  assert.throws(()=>standalone(name,''),/로드맵/);
  const html=standalone('asset.html','<a href="/spinon/a#b"><img src="/spinon/i"></a> /spinon/');
  assert.equal(html,'<a href="'+base+'a#b"><img src="'+base+'i"></a> /spinon/');
  assert.equal(source(name),raw);
});

test('빌드한 검색 색인에서만 내부 문서 경로를 정적 파일로 바꾼다',()=>{
  const original=['/','/api/','/versions','/api/cli','/doc.html',
    '/internal/0001.1-intro','//external/a','https://github.com/ohah/spinon','#top'];
  const pages=original.map(routePath=>({routePath}));
  const plugin=staticSearchLinks();
  const paths=()=>pages.map(page=>page.routePath);
  plugin.modifySearchIndexData(pages,false);
  assert.deepEqual(paths(),original);
  plugin.modifySearchIndexData(pages,true);
  plugin.modifySearchIndexData(pages,true);
  assert.deepEqual(paths(),['/','/api/','/versions.html','/api/cli.html','/doc.html',
    '/internal/0001.1-intro.html',...original.slice(6)]);
  pages.forEach(page=>plugin.extendPageData(page));
  assert.deepEqual(paths(),original);
});

test('검색 결과 준비 전에만 선택 키를 막고 조합과 일반 키 동작은 유지한다',()=>{
  function stopped({code='Enter',value='검색',isComposing=false,inside=true,loading=false,active=false}={}){
    let stopped=false;
    const modal={querySelector:selector=>selector.includes('loading')?loading:active};
    const target={value,matches:()=>inside,closest:()=>modal};
    guardSearchKeys({code,target,isComposing,stopPropagation:()=>{stopped=true;}});
    return stopped;
  }
  for(const code of ['Enter','ArrowDown','ArrowUp']){
    assert.ok(stopped({code}));
    assert.ok(stopped({code,active:true,loading:true}));
    assert.ok(stopped({code,active:true,value:''}));
    for(const options of [{active:true},{isComposing:true},{inside:false}])
      assert.equal(stopped({code,...options}),false);
  }
  assert.equal(stopped({code:'Escape'}),false);
});
