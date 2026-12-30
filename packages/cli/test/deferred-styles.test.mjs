import assert from 'node:assert/strict';
import {mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {SourceMap} from 'node:module';
import test from 'node:test';
import {compile} from '../src/bundle.mjs';
import {buildWebChunks,webChunks,snapshot} from '../src/graph.mjs';
import {developmentChunks,serveChunk} from '../src/dev-chunks.mjs';
import {digest} from '../src/graph-files.mjs';

const app="export default function App(){return <button onClick={()=>import('./panel')}>Open</button>}";
const tile=Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAF0lEQVR4nGP4z8DwHwwZGP7///+foQEAR0sIef1ucm8AAAAASUVORK5CYII=','base64');
function fixture(t,bundler) {
  const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-lazy-')));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const save=(file,code)=>writeFileSync(join(dir,file),code);
  save('App.jsx',app);
  save('panel.js',"import './panel.css';export const label='panel';");
  save('panel.css','button{height:25px}');
  const build=()=>compile(dir,'web','production',bundler,true,'document');
  return {dir,save,build};
}

for (const bundler of ['vite','rspack']) {
  test(bundler+' 지연 스타일만 있으면 처음에는 링크가 없고 개발 서버와 배포 파일이 일치한다',async t=>{
    const {dir,save}=fixture(t,bundler);
    const out=join(dir,'out');
    const report=await buildWebChunks(dir,out,bundler);
    assert.deepEqual(report.styleImports,[]);
    const [{chunkId,imports}]=report.deferredStyles;
    assert.notEqual(chunkId,'app.js');
    assert.deepEqual(imports,[{file:'panel.js',line:1,column:8,specifier:'./panel.css',resourceId:'panel.css'}]);
    const names=report.files.map(f=>f.name);
    for (const id of [chunkId,chunkId+'.map','spinon-styles.js','spinon-styles.js.map','panel.css']) assert.ok(names.includes(id));
    assert.ok(!names.includes('app.css'));
    const read=name=>readFileSync(join(out,name),'utf8');
    assert.doesNotMatch(read('index.html'),/panel\.css|<link/);
    assert.equal(read('panel.css'),'button{height:25px}');
    const analysis=JSON.parse(read('analysis.json'));
    assert.equal(analysis.totals.stylesheet.count,1);
    assert.equal(analysis.totals.javascript.count,report.chunks);
    assert.equal(analysis.totals.sourceMap.count,report.chunks);
    assert.deepEqual(JSON.parse(read('spinon-styles.js.map')).sourcesContent,[read('spinon-styles.js')]);
    const dev=await developmentChunks(dir,'web',bundler);
    assert.deepEqual(dev.report.deferredStyles,report.deferredStyles);
    const sorted=files=>files.toSorted((a,b)=>a.name<b.name?-1:a.name>b.name?1:0);
    assert.deepEqual(sorted(dev.report.files),sorted(report.files));
    const get=url=>serveChunk({url},(...args)=>args,dev,10);
    assert.deepEqual(get('/chunks/10/panel.css'),[read('panel.css'),'text/css']);
    assert.equal(get('/chunks/9/panel.css')[2],404);
    save('panel.css','button{height:41px}');
    const changed=await developmentChunks(dir,'web',bundler);
    assert.deepEqual(changed.report.files.filter((f,i)=>f.sha256!==dev.report.files[i].sha256).map(f=>f.name),['panel.css']);
  });

  test(bundler+' 중첩한 지연 JS와 공유한 클래스 조합, PNG, 가져오기를 분리한다',async t=>{
    const {save,build}=fixture(t,bundler);
    save('App.jsx',"import './base.css';"+app);
    save('base.css','button{color:red}');
    save('panel.js',"import './base.css';import './child';import './panel.css';export const next=()=>import('./next');");
    save('child.js',"import './card.module.css';globalThis.child=true;");
    save('next.js',"import './card.module.css';import './next.css';globalThis.next=true;");
    save('panel.css','@import "./more.css";button{width:77px}');
    save('more.css','button{color:blue}');
    save('next.css','button{color:green}');
    save('card.module.css','.card{composes:ink from "./ink.module.css";height:16px}');
    save('ink.module.css','.ink{background:url(tile.png)}');
    save('tile.png',tile);
    const web=await build();
    const report=await webChunks(web);
    const file=web.files;
    assert.equal(file['app.css'],'@import "./base.css";\n');
    assert.equal(file['panel.css'],'@import "./more.css";button{width:77px}');
    assert.deepEqual(file['tile.png'],tile);
    assert.deepEqual(report.deferredStyles.map(g=>g.imports.map(s=>s.resourceId)).sort(),
      [['spm-ink.css','spm-card.css','next.css'],['spm-ink.css','spm-card.css','panel.css']]);
    assert.deepEqual(report.styleImports.map(s=>s.resourceId),['base.css']);
    assert.ok(report.files.every(f=>digest(file[f.name])===f.sha256));
    for (const s of report.deferredStyles) {
      assert.equal(s.imports[0].file,'card.module.css');
      assert.ok(s.imports[1].classes.card.includes('spm_3_ink_ink'));
    }
    save('next.css','@import "./bad.css";');
    await assert.rejects(build(),e=>e.code==='BUILD' && e.details.file==='bad.css');
    save('next.css','button{}'+' '.repeat(700000));
    save('base.css','button{}'+' '.repeat(400000));
    await assert.rejects(build(),e=>e.code==='BUILD' && e.message.includes('1 MiB'));
  });
}

const imports=[{resourceId:'panel.css',file:'panel.js',line:1,column:8,specifier:'./panel.css'}];
function synthetic(source) {
  const files={};
  for (const [id,text] of [['app.js',source],['panel.js','export const value=1;']]) {
    files[id]=text;
    files[id+'.map']=JSON.stringify({version:3,file:id,sources:['src/'+id],names:[],mappings:'AAAA,0BAAoB'});
  }
  return {files,shell:'<style></style></body></html>',css:'',sheets:new Map([['panel.css',{source:'p{}'}]]),
    deferredStyles:[{chunkId:'panel.js',imports}]};
}

test('중복된 요청의 열과 뒤쪽 토큰, 같은 이름의 지역 변수와 소스맵을 보존한다',async()=>{
  const source='const $_0000=1;const f=($_0001)=>import("./panel.js");const g=()=>import("./panel.js");';
  const bundle=synthetic(source);
  const map=bundle.files['app.js.map'];
  await webChunks(bundle);
  const output=bundle.files['app.js'];
  assert.equal(output.indexOf('const g='),source.indexOf('const g='));
  assert.equal(output.split('\n')[0],source.replaceAll('import','$_0003'));
  assert.equal(output.match(/import\("\.\/panel.js"\)/g).length,1);
  assert.equal(bundle.files['app.js.map'],map);
  const location=new SourceMap(JSON.parse(map)).findEntry(0,output.indexOf('const g='));
  assert.equal(location.originalSource,'src/app.js');
  assert.equal(location.originalColumn,20);
});

test('청크가 없거나 정적 경로로 먼저 실행되거나 지연 자원이 바뀌면 내보내기 전에 거부한다',async()=>{
  for (const source of ['import "./panel.js";','const x=0;','import "./panel.js";import("./panel.js");']) {
    await assert.rejects(webChunks(synthetic(source)),{code:'BUILD'});
  }
  for (const id of ['app.css','missing.css','../panel.css','panel.css#hash']) {
    const bundle=synthetic('import("./panel.js");');
    bundle.deferredStyles[0].imports=[{...imports[0],resourceId:id}];
    await assert.rejects(webChunks(bundle),{code:'BUILD'});
  }
});

for (const bundler of ['vite','rspack']) for (const platform of ['android','ios']) {
  test(bundler+' '+platform+'의 지연 청크는 필요한 스타일을 공유하고 진입 파일을 만들지 않는다',async t=>{
    const {dir,save}=fixture(t,bundler);
    save('panel.js',"import './shared.css';import './panel.css';export const open=()=>import('./next');");
    save('next.js',"import './shared.css';import './next.css';globalThis.ready=true;");
    save('shared.css','button{width:33px}');
    save('panel.css','@import url(child.css);button{height:16px}');
    save('child.css','button{color:green}');
    save('next.css','button{height:32px}');
    const runtime='runtime:0.1.0:chunk-styles';
    const build=async()=>{
      const {files,images,css,font,sheets,deferredStyles}=await compile(dir,platform,'production',bundler,true,'document');
      const graph=groups=>snapshot(files,platform,'sample',runtime,images,css,font,sheets,groups);
      const {manifest,files:objects}=graph(deferredStyles);
      assert.deepEqual(manifest.chunks.find(c=>c.kind==='entry').resourceIds,[]);
      assert.ok(!manifest.resources.some(r=>r.id==='app.css'));
      assert.deepEqual(manifest.chunks.filter(c=>c.resourceIds.length).map(c=>c.resourceIds).sort(),
        [['shared.css','next.css'],['shared.css','panel.css']]);
      const panel=manifest.resources.find(r=>r.id==='panel.css');
      assert.deepEqual(panel.references,[{kind:'stylesheet-import',resourceId:'child.css'}]);
      assert.equal(objects.get(panel.objectId).toString(),'@import "./child.css";button{height:16px}');
      const [one,two]=deferredStyles;
      const replace=id=>[{...one,imports:[{resourceId:id}]},two];
      for (const groups of [[],[one,one,two],replace('missing.css'),replace('child.css'),replace('app.css'),
        [{...one,chunkId:'app.js'},two],[{...one,imports:[...one.imports,...one.imports]},two]]) {
        assert.throws(()=>graph(groups),{code:'BUILD'});
      }
      return {manifest,deferredStyles,hashes:new Map(manifest.resources.map(r=>[r.id,r.objectId]))};
    };
    const first=await build();
    const dev=await developmentChunks(dir,platform,bundler);
    assert.deepEqual(dev.report.deferredStyles,first.deferredStyles);
    assert.ok(!dev.report.files.some(f=>f.name==='app.css'));
    save('child.css','button{color:blue}');
    const next=await build();
    assert.deepEqual(next.manifest.chunks,first.manifest.chunks);
    assert.deepEqual([...next.hashes.keys()].filter(k=>next.hashes.get(k)!==first.hashes.get(k)),['child.css']);
  });
}
