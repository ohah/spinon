import test from 'node:test';
import assert from 'node:assert/strict';
import {mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {compile} from '../src/bundle.mjs';
import {graphStyle} from '../src/graph-font.mjs';
import {buildWebChunks,snapshot} from '../src/graph.mjs';
import {developmentChunks} from '../src/dev-chunks.mjs';
import {digest} from '../src/graph-files.mjs';

const bytes=readFileSync(new URL('../../../tests/fixtures/resources/c15/Ahem.ttf',import.meta.url));
const id='spinon:///fonts/4168656d.ttf';
const face='@font-face { font-family: "Ahem"; src: url("./face.ttf") format("truetype"); }';
const entry='@import "./base.css";\n@import "./theme.css";\np { font-family: "Ahem"; }';
const theme='@import "./spacing.css";\r\np { color: red; }';
const style='p { padding: 17px; }';
function setup(t) {
  const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-import-')));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const save=(name,value)=>writeFileSync(join(dir,name),value);
  save('App.jsx','export default function App(){return <p>MMMM</p>}');
  save('App.css',entry);
  save('base.css','p { padding: 4px; }');
  save('theme.css',theme+'\n'+face);
  save('spacing.css',style);
  save('face.ttf',bytes);
  return {dir,save};
}

test('선언을 둔 파일만 글꼴을 참조하고 다른 스타일의 바이트는 유지한다',t=>{
  const {dir,save}=setup(t);
  for(const owner of ['app.css','theme.css','spacing.css']){
    save('theme.css',theme+(owner==='theme.css'?face:''));
    save('spacing.css',style+(owner==='spacing.css'?face:''));
    const {sheets,font}=graphStyle(dir,entry+(owner==='app.css'?face:''));
    assert.equal(font.id,id);
    assert.deepEqual(font.bytes,bytes);
    assert.equal(font.owner,owner);
    for(const [key,{source}] of sheets){
      assert.equal(source.includes('/* '+id+' */'),key===owner);
      assert.doesNotMatch(source,/@font-face|url\(/i);
    }
  }
});

test('다른 파일의 중복 선언, 외부 주소, 경로 이탈, 파일 링크와 중첩을 거부한다',t=>{
  const {dir,save}=setup(t);
  const bad=text=>assert.throws(()=>graphStyle(dir,text),{code:'BUILD'});
  bad(entry+face);
  symlinkSync(join(dir,'face.ttf'),join(dir,'link.ttf'));
  for(const text of [
    face+face,face.replace('Ahem','Other'),face.replace('face.ttf','link.ttf'),
    face.replace('./face.ttf','../face.ttf'),face.replace('./face.ttf','https://example.org/f.ttf'),
    face.replace('truetype','woff'),face.replace('format','local'),face+'p{background:url(./x.png)}',
    '@media screen{'+face+'}',face+'@import "./late.css";',
    face+'/* '+id+' */',face+'p { background: u\\72l(x) }',
  ]){
    save('theme.css',theme+'\n'+text);
    bad(entry);
  }
  save('theme.css',theme+'\r\n'+face+'\r\np { background: url(x) }');
  assert.throws(()=>graphStyle(dir,entry),error=>{
    assert.equal(error.code,'BUILD');
    assert.equal(error.details.file,'theme.css');
    assert.equal(error.details.line,4);
    assert.equal(error.details.column,17);
    return true;
  });
  save('theme.css',theme+face);
  save('base.css',face);
  bad(entry);
  save('base.css','p{}');
  const short='@import "./theme.css";';
  const remaining=1048576-Buffer.byteLength(short+theme+face);
  save('spacing.css',' '.repeat(remaining));
  assert.equal(graphStyle(dir,short).sheets.size,3);
  save('spacing.css',' '.repeat(remaining+1));
  bad(short);
});

for(const bundler of ['vite','rspack']){
  test(bundler+' 웹은 원문을 사용하고 모바일은 가져오기 다음에 글꼴을 한 번 연결한다',async t=>{
    const {dir,save}=setup(t);
    for(const root of [false,true]){
      const css=entry+(root?face:'');
      const child=theme+(root?'':face);
      save('App.css',css);
      save('theme.css',child);
      const out=join(dir,root?'root':'nested');
      const report=await buildWebChunks(dir,out,bundler);
      const dev=await developmentChunks(dir,'web',bundler);
      const read=name=>readFileSync(join(out,name));
      for(const [file,value] of Object.entries({'app.css':css,'theme.css':child,'spacing.css':style,'face.ttf':bytes})){
        assert.deepEqual(read(file),Buffer.from(value));
        assert.deepEqual(Buffer.from(dev.files[file]),Buffer.from(value));
      }
      assert.match(read('index.html').toString(),/<link rel="stylesheet" href="\.\/app\.css">/);
      const {totals}=JSON.parse(read(report.analysis));
      assert.equal(totals.stylesheet.count,4);
      assert.equal(totals.font.bytes,bytes.length);
      for(const platform of ['android','ios']){
        const compiled=await compile(dir,platform,'production',bundler,true,'document');
        const graph=snapshot(compiled.files,platform,'local','v1',compiled.images,compiled.css,compiled.font,compiled.sheets);
        const refs=name=>graph.manifest.resources.find(r=>r.id===name).references;
        const edge=resourceId=>({kind:'stylesheet-import',resourceId});
        const asset={kind:'asset-url',resourceId:id};
        assert.deepEqual(refs('app.css'),[edge('base.css'),edge('theme.css'),...(root?[asset]:[])]);
        assert.deepEqual(refs('theme.css'),[edge('spacing.css'),...(root?[]:[asset])]);
        const fonts=graph.manifest.resources.filter(r=>r.kind==='font');
        assert.equal(fonts.length,1);
        assert.equal(fonts[0].objectId,'sha256:'+digest(bytes));
        assert.ok(graph.manifest.chunks.every(c=>!c.resourceIds.includes(id)));
      }
    }
    const before=await developmentChunks(dir,'android',bundler);
    save('spacing.css','p { padding: 26px; }');
    const after=await developmentChunks(dir,'android',bundler);
    assert.deepEqual(after.report.files.filter((f,i)=>before.report.files[i].sha256!==f.sha256).map(f=>f.name),['spacing.css']);
  });
}
