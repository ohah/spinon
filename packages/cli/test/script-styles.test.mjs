import assert from 'node:assert/strict';
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {compile} from '../src/bundle.mjs';
import {developmentChunks} from '../src/dev-chunks.mjs';
import {digest} from '../src/graph-files.mjs';
import {snapshot,webChunks} from '../src/graph.mjs';

const app='export default function App(){return <div className="tag">Example</div>}';
const base='.tag {height:32px;color:red}';
const nested='.tag {margin-left:9px;color:blue}';
const last='.tag {width:78px;color:green}';
const face='@font-face {font-family:"Ahem";src:url("./face.ttf") format("truetype")}';
const expected=['base.css','component.css','last.css'];
const at=(file,line)=>error=>error.code==='BUILD' && error.details.file===file &&
  (!line || error.details.line===line && error.details.column>0);
function setup(t,bundler) {
  const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-script-style-')));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const save=(name,body)=>writeFileSync(join(dir,name),body);
  const entry=source=>save('App.jsx',source+'\n'+app);
  const build=(platform='web')=>compile(dir,platform,'production',bundler,true,'document');
  save('base.css',base);
  save('component.css',nested);
  save('last.css',last);
  mkdirSync(join(dir,'src'));
  save('src/part.jsx',"import '../component.css';\nexport function Box(){return <p/>}");
  entry("import './base.css';\nexport {Box} from './src/part';\nimport './last.css';");
  return {dir,save,entry,build};
}
for (const bundler of ['vite','rspack']) {
  test(bundler+' 해석 순서와 JS 원본 위치, 웹 스타일과 두 모바일 그래프가 일치한다',async t=>{
    const {dir,save,build}=setup(t,bundler);
    const web=await build();
    const report=await webChunks(web);
    assert.deepEqual(report.styleImports,[
      {file:'App.jsx',line:1,column:8,specifier:'./base.css',resourceId:'base.css'},
      {file:'src/part.jsx',line:1,column:8,specifier:'../component.css',resourceId:'component.css'},
      {file:'App.jsx',line:3,column:8,specifier:'./last.css',resourceId:'last.css'},
    ]);
    assert.match(web.files['index.html'],/<link rel="stylesheet" href="\.\/app\.css">/);
    assert.equal(web.files['app.css'],expected.map(id=>'@import "./'+id+'";\n').join(''));
    for (const name of expected) assert.equal(web.files[name],readFileSync(join(dir,name),'utf8'));
    for (const [name,data] of Object.entries(web.files)) if (/\.(js|map)$/.test(name)) {
      assert.ok(!data.includes(nested) && !data.includes(dir),name);
    }
    for (const platform of ['ios','android']) {
      const {files,images,css,font,sheets,styleImports}=await build(platform);
      assert.deepEqual(styleImports,report.styleImports);
      const {manifest}=snapshot(files,platform,'example','dev',images,css,font,sheets);
      const styles=manifest.resources.filter(r=>r.kind==='stylesheet');
      assert.deepEqual(styles.map(r=>r.id),['app.css',...expected]);
      assert.deepEqual(styles[0].references,expected.map(resourceId=>({kind:'stylesheet-import',resourceId})));
      for (const {id,objectId} of styles) assert.equal(objectId,'sha256:'+digest(web.files[id]));
    }
    for (const platform of ['web','ios','android']) {
      save('component.css',nested);
      const one=await developmentChunks(dir,platform,bundler);
      save('component.css',nested.replace('9px','27px'));
      const two=await developmentChunks(dir,platform,bundler);
      assert.deepEqual(one.report.styleImports,report.styleImports);
      assert.deepEqual(two.report.files.map(f=>f.name),one.report.files.map(f=>f.name));
      assert.deepEqual(two.report.files.filter((f,i)=>f.sha256!==one.report.files[i].sha256).map(f=>f.name),['component.css']);
    }
  });
  test(bundler+' 순환과 중복, 자동 App.css와 명시적인 적용 위치를 구분한다',async t=>{
    const {entry,save,build}=setup(t,bundler);
    save('a.js',"import './b';import './base.css'");
    save('b.js',"import './a';import './component.css'");
    save('App.css','@import "./theme.css";\n.tag{padding:3px}');
    save('theme.css','.tag{margin:0}');
    entry("import './a';import './component.css';import './last.css';import './last.css'");
    const implicit=await build();
    assert.deepEqual(implicit.sheets.get('app.css').imports,['component.css','base.css','last.css','theme.css']);
    entry("import './base.css';import './App.css';import './last.css';import './App.css'");
    const middle=await build();
    assert.deepEqual(middle.sheets.get('app.css').imports,['base.css','spinon-entry.css','last.css']);
    assert.deepEqual(middle.sheets.get('spinon-entry.css').imports,['theme.css']);
    assert.ok(!middle.css.includes('padding'));
    save('spinon-entry.css',base);
    entry("import './App.css';import './spinon-entry.css'");
    await assert.rejects(build(),{code:'BUILD'});
    entry("import './base.css';import './App.css'");
    assert.deepEqual((await build()).sheets.get('app.css').imports,['base.css','theme.css']);
    entry("// import './last.css'\nconst name='./base.css';");
    assert.equal((await build()).styleImports,undefined);
  });
  test(bundler+' 글꼴은 실제 소유 파일에 연결하고 웹 원문을 유지한다',async t=>{
    const {entry,save,build}=setup(t,bundler);
    save('face.ttf',readFileSync(new URL('../../../tests/fixtures/resources/c15/Ahem.ttf',import.meta.url)));
    save('App.css',face);
    entry("import './App.css';");
    const web=await build();
    await webChunks(web);
    assert.equal(web.files['app.css'],face);
    assert.ok(!web.files['index.html'].includes('<style>'));
    entry("import './App.css';import './last.css';");
    const mobile=await build('android');
    assert.equal(mobile.font.owner,'spinon-entry.css');
    assert.equal(mobile.sheets.get(mobile.font.owner).webSource,face);
    save('last.css',face);
    await assert.rejects(build(),at('last.css'));
  });
  test(bundler+' 지연 JS의 공유 스타일과 처음 적용할 스타일을 구분한다',async t=>{
    const {save,build}=setup(t,bundler);
    const entry=source=>save('App.jsx',source+';export default function App(){return <button onClick={open}>Open</button>}');
    const open="const open=()=>import('./src/labels')";
    const imports="import '../base.css';\nimport {btn} from '../box.module.css';";
    save('box.module.css','.btn{color:green}');
    save('row.module.css','.row{composes:btn from "./box.module.css"}');
    save('src/labels.js',imports+"\nexport const label='Loaded '+btn;");
    for (const [name,extra] of [['box',[]],['row',['spm-row.css']]]) {
      entry("import './base.css';\nimport './"+name+".module.css';\n"+open);
      const order=['base.css','spm-box.css',...extra];
      const web=await build();
      const {styleImports}=await webChunks(web);
      assert.deepEqual(styleImports.map(s=>s.resourceId),order);
      assert.deepEqual(styleImports.map(s=>s.file),extra.length?['App.jsx','row.module.css','App.jsx']:['App.jsx','App.jsx']);
      assert.equal(web.files['app.css'],order.map(id=>'@import "./'+id+'";\n').join(''));
      for (const platform of ['ios','android']) {
        const {files,images,css,font,sheets,styleImports:mobile}=await build(platform);
        assert.deepEqual(mobile,styleImports);
        const {manifest}=snapshot(files,platform,'dev.test','runtime:1',images,css,font,sheets);
        assert.deepEqual(manifest.resources.find(r=>r.id==='app.css').references.map(r=>r.resourceId),order);
        assert.deepEqual(manifest.chunks.filter(c=>c.resourceIds.includes('app.css')).map(c=>c.kind),['entry']);
        assert.ok(manifest.chunks.some(c=>c.dependencies.some(d=>d.kind==='dynamic')));
      }
    }
    save('src/labels.js',imports+"\nexport {btn}");
    const reexport=await build();
    await webChunks(reexport);
    const maps=Object.keys(reexport.files).filter(k=>k.endsWith('.js.map') && k!=='app.js.map')
      .map(k=>JSON.parse(reexport.files[k]));
    const source=bundler==='vite'?'spinon/sheet/box.module.css.js':'box.module.css';
    const map=maps.find(m=>m.sources.includes(source));
    assert.ok(map?.mappings.length);
    assert.ok(map.sourcesContent[map.sources.indexOf(source)].includes('spm_3_box_btn'));
    assert.ok(maps.every(m=>m.sources.every(s=>!s.startsWith('/') && !s.includes('..'))));
    entry("import './base.css';"+open);
    const partial=await build();
    const pending=await webChunks(partial);
    assert.deepEqual(pending.deferredStyles[0].imports.map(i=>[i.resourceId,i.file,i.line,i.column]),
      [['spm-box.css','src/labels.js',2,19]]);
    assert.equal(partial.files['app.css'],'@import "./base.css";\n');
    for (const platform of ['android','ios']) {
      const {deferredStyles}=await build(platform);
      assert.deepEqual(deferredStyles[0].imports,pending.deferredStyles[0].imports);
    }
    save('identical.css',base);
    entry("import './identical.css';import './box.module.css';"+open);
    const different=await build();
    assert.deepEqual((await webChunks(different)).deferredStyles[0].imports.map(s=>s.resourceId),['base.css']);
    for (const platform of ['android','ios']) {
      const {deferredStyles}=await build(platform);
      assert.deepEqual(deferredStyles[0].imports.map(s=>[s.resourceId,s.line]),[['base.css',1]]);
    }
    entry("import './base.css';import './box.module.css';"+open);
    save('src/labels.js',"export const load=()=>import('../base.css')");
    await assert.rejects(build(),at('src/labels.js',1));
    save('src/labels.js',"export {btn} from '../box.module.css'");
    await assert.rejects(build(),at('src/labels.js',1));
    entry("import './box.module.css';import 'spinon:sheet/box.module.css.js';"+open);
    save('src/labels.js',"export const btn='btn'");
    await assert.rejects(build(),{code:'BUILD'});
  });
  test(bundler+' 동적 경로와 잘못된 참조는 원본에서 거부한다',async t=>{
    const {dir,entry,save,build}=setup(t,bundler);
    symlinkSync(join(dir,'base.css'),join(dir,'link.css'));
    for (const statement of ["import('./base.css')","require('./base.css')","export * from './base.css'",
      "import css from './base.css'","import './theme.module.css'","import './base.css?raw'",
      "import '../base.css'","import './app.css'","import './missing.css'","import './link.css'"]) {
      entry('\n'+statement);
      await assert.rejects(build(),at('App.jsx',2));
    }
    entry("export const open=()=>import('./src/part')");
    for (const platform of ['android','ios']) {
      // Vite는 사용하지 않은 함수를 지우고 Rspack은 해당 청크를 보존한다.
      if (bundler==='vite') await assert.rejects(build(platform),at('src/part.jsx',1));
      else assert.equal((await build(platform)).deferredStyles[0].imports[0].resourceId,'component.css');
    }
    entry("import './base.css'");
    for (const body of [Buffer.from([255]),' '.repeat(1048576),'@import "./base.css";', 'p{background:url(x)}']) {
      save('base.css',body);
      await assert.rejects(build(),at('base.css'));
    }
    save('base.css',base);
    save('App.css','p{}\n.tag{background:url(x)}');
    await assert.rejects(build(),at('App.css',2));
  });
  test(bundler+' 패키지의 미검사 CSS를 조용히 누락하지 않는다',async t=>{
    const {dir,entry,save,build}=setup(t,bundler);
    mkdirSync(join(dir,'node_modules/theme'),{recursive:true});
    save('node_modules/theme/index.js',"import './color.css'");
    save('node_modules/theme/package.json','{"name":"theme","main":"index.js","type":"module"}');
    save('node_modules/theme/color.css',last);
    entry("import 'theme';");
    await assert.rejects(build(),{code:'BUILD'});
  });
}
