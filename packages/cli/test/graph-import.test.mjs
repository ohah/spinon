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
  for(const css of ['p {}'+entry,'@import "./size.css" screen;','@import url("./size.css") screen;',entry+entry,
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

test('같은 폴더의 문자열과 URL 표기는 웹 원문과 모바일 자식의 순서를 보존한다',t=>{
  const dir=project(t);
  const normal='@import "./size.css";';
  const entries=[];
  for (const path of ['size.css','./size.css']) for (const quote of ['',"'",'"']) {
    const value=quote+path+quote;
    if (quote) entries.push(value);
    for (const fn of ['url','URL','uRl']) for (const gap of ['',' ','\r\n\f\t']) {
      entries.push(fn+'('+gap+value+gap+')');
    }
  }
  for (const value of entries) {
    const source='\n @import \t'+value+' \t;\r\np{color:red}';
    const {css,sheets}=graphStyle(dir,source);
    assert.equal(css,'\n '+normal+'\r\np{color:red}');
    assert.equal(sheets.get('app.css').webSource,source);
    assert.deepEqual(sheets.get('app.css').imports,['size.css']);
    assert.equal(sheets.get('size.css').source,size);
  }
  assert.equal(graphStyle(dir,normal).sheets.get('app.css').webSource,undefined);
  for (const path of ['size.css','./size.css']) {
    const bad='  @import url('+path+');p{background:url(absent.png)}';
    assert.throws(()=>graphStyle(dir,bad),e=>e.code==='BUILD' && e.details.file==='App.css' &&
      e.details.line===1 && e.details.column===bad.indexOf('url(absent')+1);
  }
});

test('혼합 주소의 우회·중복과 변환 전후 합계 초과를 각각 거부한다',t=>{
  const dir=project(t);
  symlinkSync(join(dir,'size.css'),join(dir,'link.css'));
  const refuse=text=>assert.throws(()=>graphStyle(dir,text),{code:'BUILD'});
  for (const path of ['//host/size.css','file:///size.css','../size.css','%73ize.css','s\\69ze.css','size.css?x',
    'size.css#x','././size.css','/size.css','link.css','app.css','size.css/**/','\u00a0size.css','Size.css','size.css\0']) {
    for (const value of ["'"+path+"'","url('"+path+"')",'url('+path+')']) refuse('@import '+value+';');
  }
  for (const address of ['"size.css\'','url("size.css\')','url("size.css") layer','url(size.css) supports(display:grid)',
    'url(size.css) print','url(size.css)/**/','url (size.css)','url(size.css','size.css','url(size.css))','url(/**/size.css)']) {
    refuse('@import '+address+';');
  }
  refuse('@import url(size.css);@import "./size.css";');
  refuse('@import "./base.css";@import url(size.css);');
  writeFileSync(join(dir,'size.css'),"@import 'size.css';");
  refuse('@import url(size.css);');
  const neat='@import "./size.css";';
  const child='p{}'.padEnd(1048576-neat.length);
  writeFileSync(join(dir,'size.css'),child);
  assert.equal(graphStyle(dir,"@import 'size.css';").css,neat);
  refuse('@import url(  "size.css"  );');
  writeFileSync(join(dir,'size.css'),child+' ');
  assert.throws(()=>graphStyle(dir,"@import 'size.css';"),e=>e.code==='BUILD' && e.message.includes('변환된'));
});

for (const bundler of ['vite','rspack']) {
  test(bundler+' 개발 청크에서 JS가 지정한 App.css 순서와 모바일 참조를 유지한다',async t=>{
    const dir=project(t);
    const script="import './App.css';import './more.css';export default function App(){return <p/>}";
    writeFileSync(join(dir,'App.jsx'),script);
    const style="@import 'base.css';p{color:pink}";
    writeFileSync(join(dir,'App.css'),style);
    writeFileSync(join(dir,'base.css'),'@import url(size.css);p{color:blue}');
    const web=await developmentChunks(dir,'web',bundler);
    assert.equal(web.files['app.css'],'@import "./spinon-entry.css";\n@import "./more.css";\n');
    assert.equal(web.files['spinon-entry.css'],style);
    assert.equal(web.files['base.css'],'@import url(size.css);p{color:blue}');
    for (const platform of ['ios','android']) {
      const device=await developmentChunks(dir,platform,bundler);
      const styles=device.report.files.filter(item=>item.name.endsWith('.css'));
      assert.deepEqual(styles.map(item=>item.name),['app.css','spinon-entry.css','base.css','size.css','more.css']);
      assert.equal(styles[1].sha256,digest('@import "./base.css";p{color:pink}'));
      assert.equal(styles[2].sha256,digest('@import "./size.css";p{color:blue}'));
    }
  });
}
