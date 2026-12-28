import assert from 'node:assert/strict';
import {mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import test from 'node:test';
import {graphStyle} from '../src/graph-font.mjs';
import {compile} from '../src/bundle.mjs';
import {snapshot,buildWebChunks} from '../src/graph.mjs';
import {developmentChunks} from '../src/dev-chunks.mjs';
import {digest} from '../src/graph-files.mjs';

const entry='@import "./base.css";\r\n@import "./more.css";\np { color: green }';
const base='@import "./size.css";\np { color: red }';
const more='p { color: blue }';
const size='p { padding: 7px }';
function project(t) {
  const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-styles-')));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  for (const [name,source] of Object.entries({'App.css':entry,'base.css':base,'more.css':more,'size.css':size,
    'App.jsx':'export default function App(){return <p>스타일</p>}'})) writeFileSync(join(dir,name),source);
  return dir;
}

test('스타일 가져오기는 명시적 경로와 파일별 순서, 합산 바이트와 깊이를 검사한다',t=>{
  const dir=project(t);
  const {sheets}=graphStyle(dir,entry);
  for (const text of ['p{background:url(x)}','p{background:URL(https://example.org/a.png)}',
      'p{background:image-set("a.png" 1x)}','p{background:u\\72l(x)}']) {
    assert.throws(()=>graphStyle(dir,text),{code:'BUILD'});
  }
  assert.deepEqual([...sheets.keys()],['app.css','base.css','size.css','more.css']);
  symlinkSync(join(dir,'size.css'),join(dir,'link.css'));
  for(const path of ['//example.test/a.css','https://example.org/a.css','./../app.css','./link.css',
    './app.css','./size.css?raw','./missing.css','./Base.css','./_/'+'a.css','./a\\62.css']) {
    assert.throws(()=>graphStyle(dir,'@import "'+path+'";'),{code:'BUILD'});
  }
  for(const css of ['p {}'+entry,'@import "./size.css" screen;','@import url("./size.css");',entry+entry,
    '@IMPORT "./size.css";','@import "./base.css";@import "./size.css";',entry+'@font-face{}']) {
    assert.throws(()=>graphStyle(dir,css),{code:'BUILD'});
  }
  for(const input of ['','\0','</Style>','@import "./base.css";','p {','p{background:url(https://example.org)}',
    'p{background:image-set("x.png" 1x)}','p{background:u\\72l(x)}',Buffer.from([255]),' '.repeat(1048576)]) {
    writeFileSync(join(dir,'size.css'),input);
    assert.throws(()=>graphStyle(dir,entry),error=>error.code==='BUILD');
  }
  for(let i=1;i<=32;i++) writeFileSync(join(dir,i+'.css'),i===32?size:'@import "./'+(i+1)+'.css";');
  assert.equal(graphStyle(dir,'@import "./2.css";').sheets.size,32);
  assert.throws(()=>graphStyle(dir,'@import "./1.css";'),{code:'BUILD'});
});

for(const bundler of ['vite','rspack']) {
  test(bundler+'의 프로덕션과 개발 청크는 자식의 변경과 부모 해시를 분리한다',async t=>{
    const dir=project(t);
    const out=join(dir,'site');
    const report=await buildWebChunks(dir,out,bundler);
    const data=JSON.parse(readFileSync(join(out,report.analysis)));
    assert.equal(data.totals.stylesheet.count,4);
    assert.equal(data.embedded.totals.stylesheet.contentBytes,0);
    const expected={'app.css':entry,'base.css':base,'size.css':size,'more.css':more};
    const dev=await developmentChunks(dir,'web',bundler);
    for(const [name,text] of Object.entries(expected)) {
      assert.equal(readFileSync(join(out,name),'utf8'),text);
      assert.equal(dev.files[name],text);
    }
    const {files,images,css,font,sheets}=await compile(dir,'ios','production',bundler,true,'document');
    const {manifest}=snapshot(files,'ios','example','dev',images,css,font,sheets);
    const styles=manifest.resources.filter(r=>r.kind==='stylesheet');
    assert.deepEqual(styles.map(r=>r.references?.map(x=>x.resourceId)??[]),[['base.css','more.css'],['size.css'],[],[]]);
    for(const {id,objectId} of styles) assert.equal(objectId,'sha256:'+digest(expected[id]));
    const one=await developmentChunks(dir,'android',bundler);
    writeFileSync(join(dir,'size.css'),size.replace('7px','32px'));
    const two=await developmentChunks(dir,'android',bundler);
    assert.deepEqual(two.report.files.filter((file,i)=>file.sha256!==one.report.files[i].sha256).map(f=>f.name),['size.css']);
  });
}
