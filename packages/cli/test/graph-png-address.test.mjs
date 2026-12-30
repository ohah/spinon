import assert from 'node:assert/strict';
import {mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {build} from 'vite';
import {spinonVite} from '../plugins.mjs';
import {hostBoundary} from '../src/boundary.mjs';
import {developmentChunks} from '../src/dev-chunks.mjs';
import {digest} from '../src/graph-files.mjs';
import {projectSources} from '../src/project-graph.mjs';
import {address,field,file,project} from '../scripts/png-address/fixture.mjs';
import {changed,image,imageId,save,tile} from '../scripts/asset-urls/fixture.mjs';

function setup(t){
  const root=realpathSync(mkdtempSync(join(tmpdir(),'spinon-image-address-')));
  t.after(()=>rmSync(root,{recursive:true,force:true}));
  save(root,project);
  return root;
}
const rows=g=>g.imports.filter(r=>r.file===file);
const picture=(id=null)=>({kind:'image',file:image,resourceId:id});

for(const bundler of ['vite','rspack']){
  for(const platform of ['web','ios','android']){
    test(bundler+' '+platform+' 지연 PNG 주소와 원본 지도, 그림만 바꿨을 때의 출력 파일을 확인한다',async t=>{
      const root=setup(t),load=()=>developmentChunks(root,platform,bundler);
      const first=await load(),web=platform==='web';
      const graph=first.report.projectGraph;
      assert.deepEqual(rows(graph),[{file,line:1,column:37,kind:'url',specifier:address,target:picture(web?null:imageId)}]);
      const [lazy]=graph.modules.find(m=>m.file===file).outputChunkIds;
      assert.match(lazy,/^chunk-[\w-]+\.js$/);
      const code=first.files[lazy];
      assert.doesNotMatch(code,/new URL\s*\(|import\.meta\.url/);
      const map=JSON.parse(first.files[lazy+'.map']);
      assert.equal(map.sourcesContent[map.sources.indexOf(file)],project[file]);
      assert.ok(!first.files['app.js'].includes(imageId));
      assert.ok(!first.files['app.js'].includes(tile.toString('base64')));
      writeFileSync(join(root,image),changed);
      const next=await load();
      if(web){
        assert.ok(code.includes(tile.toString('base64')));
        const [second]=next.report.projectGraph.modules.find(m=>m.file===file).outputChunkIds;
        assert.ok(next.files[second].includes(changed.toString('base64')));
      }else{
        assert.ok(code.includes(imageId));
        assert.ok(!code.includes(tile.toString('base64')));
        const objects=b=>Object.fromEntries(b.report.files.map(f=>[f.name,f.sha256]));
        const previous=objects(first);
        assert.equal(previous[imageId],digest(tile));
        assert.deepEqual(objects(next),{...previous,[imageId]:digest(changed)});
      }
    });
  }

  test(bundler+' 같은 PNG의 기본 가져오기·URL·배경을 구분하고 합성한 이름이 지역 변수를 가리지 않는다',async t=>{
    const root=setup(t);
    const code="import icon from '"+address+"'\r\n"+
      'const _spinonPng="fail"\r\n'+
      'function duplicate(_spinonPng2:string){return '+field+'===icon && _spinonPng2===""}\r\n'+
      'export const picture=duplicate("")?'+field+':_spinonPng';
    save(root,{[file]:code,'App.css':'body{background-image:url('+image+')}','spinon.json':project['spinon.json']});
    const {report}=await developmentChunks(root,'ios',bundler);
    const graph=report.projectGraph;
    const found=rows(graph);
    assert.deepEqual(found.map(r=>[r.line,r.kind]),[[1,'static'],[3,'url'],[4,'url']]);
    for(const row of found){
      assert.deepEqual(row.target,picture(imageId));
      assert.equal(row.column,code.split('\r\n')[row.line-1].indexOf("'"+address+"'")+1);
    }
    assert.deepEqual(graph.styles[0].imports[0].target,picture(imageId));
    assert.equal(report.files.filter(f=>f.name===imageId).length,1);
  });

  test(bundler+' 생략한 현재 폴더와 고정 템플릿의 원본 표기를 보존한다',async t=>{
    const root=setup(t),local='tile.png';
    save(root,{...project,'ui/tile.png':tile,[file]:'export const picture=new URL(`tile.png`,import.meta.url).href'});
    const {report}=await developmentChunks(root,'web',bundler);
    assert.deepEqual(rows(report.projectGraph),[{file,line:1,column:30,kind:'url',specifier:local,
      target:{kind:'image',file:'ui/tile.png',resourceId:null}}]);
  });

  test(bundler+' 원본 주소가 가리키는 경계 밖의 경로와 링크·매개변수를 빌드에서 거부한다',async t=>{
    const root=setup(t);
    symlinkSync(join(root,image),join(root,'ui/linked.png'));
    symlinkSync(join(root,'images'),join(root,'ui/images'));
    for(const name of ['../../outside.png','./missing.png','./linked.png','./images/panel/tile.png',
      address+'?raw',address+'#x','../images/../'+image,'../node_modules/tile.png']){
      writeFileSync(join(root,file),project[file].replace(address,name));
      await assert.rejects(developmentChunks(root,'android',bundler),{code:'BUILD',details:{file,line:1,column:37}});
    }
  });
}

test('문자열과 주석, URL 객체, 지역 URL, 다른 기준 주소의 사용을 바꾸지 않는다',t=>{
  const root=setup(t);
  const trace=projectSources(root);
  const {plugin}=hostBoundary(root,'web',true,undefined,undefined,undefined,trace);
  const id=join(root,file);
  for(const code of [
    'const s="'+field+'"; // '+field,'function f(URL){return '+field+'}',
    'const s='+field.replace('.href',''),'const s='+field.replace('import.meta.url','base'),
    'const s='+field.replace(address,'https://example.org/icon.png'),
    'const s='+field.replace(address,'./font.ttf'),'const s='+field.replace("'"+address+"'",'dynamic'),
  ]){
    assert.equal(plugin.transform(code,id),undefined);
    assert.deepEqual(trace.read().imports,[]);
  }
});

test('괄호가 앞의 return과 typeof를 식별자에서 분리한다',t=>{
  const root=setup(t);
  const trace=projectSources(root);
  const {plugin}=hostBoundary(root,'web',true,undefined,undefined,undefined,trace);
  const value='('+field.slice(0,-5)+').href';
  const {code}=plugin.transform('function f(){return'+value+'} const kind=typeof'+value,join(root,file));
  assert.match(code,/return\(_spinonPng\)/);
  assert.match(code,/typeof\(_spinonPng\)/);
  assert.equal(code.match(/import _spinonPng/g).length,1);
});

test('href 대입, 구조 분해, 반복문, 삭제와 증감식을 가져온 변수로 바꾸지 않는다',t=>{
  const root=setup(t);
  for(const text of ['X="v"','delete X','X++','[X]=a','({a:X}=b)','for(X of a){}','for(X in a){}','(X as string)="v"']){
    const boundary=hostBoundary(root,'ios',true,undefined,undefined,undefined,projectSources(root));
    assert.throws(()=>boundary.plugin.transform(text.replace('X',field),join(root,file)),/읽기/);
    assert.equal(boundary.failure.code,'BUILD');
  }
});

test('Vite에서 다른 그림으로 해석한 결과는 출력하지 않는다',async t=>{
  const root=setup(t);
  writeFileSync(join(root,'other.png'),changed);
  const {config,write}=await spinonVite({project:root});
  config.plugins.push({name:'test',enforce:'pre',resolveId(id){
    if(id===address)return join(root,'other.png');
  }});
  const result=await build(config);
  await assert.rejects(write(result,join(root,'out')),{code:'BUILD',message:/PNG 주소의 해석 대상/});
});
