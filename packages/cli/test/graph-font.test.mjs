import assert from 'node:assert/strict';
import { mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import test from 'node:test';
import { compile } from '../src/bundle.mjs';
import { graphStyle } from '../src/graph-font.mjs';
import { snapshot,embeddedSource,buildWebChunks } from '../src/graph.mjs';
import { digest } from '../src/graph-files.mjs';

const css='@font-face { font-family: "Ahem"; src: url("./face.ttf") format("truetype"); }\np { font: 20px Ahem }';
const font=readFileSync(new URL('../../../tests/fixtures/resources/c15/Ahem.ttf',import.meta.url));
const png=readFileSync(new URL('../../../assets/spinon-icon-192.png',import.meta.url));
function project(t) {
  const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-graph-font-')));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  writeFileSync(join(dir,'face.ttf'),font);
  writeFileSync(join(dir,'App.css'),css);
  writeFileSync(join(dir,'icon.png'),png);
  writeFileSync(join(dir,'next.js'),"import src from './icon.png';export const image=src;");
  writeFileSync(join(dir,'App.jsx'),"export default function App(){return <button onClick={()=>import('./next.js')}>열기</button>}");
  return dir;
}

test('잘못된 URL·이름·글꼴 내용과 중첩·중복·미지원 선언은 빌드 오류다',t=>{
  const dir=project(t);
  symlinkSync(join(dir,'face.ttf'),join(dir,'link.ttf'));
  for (const path of ['link.ttf','../face.ttf','face.ttf?x','face.ttf#x','missing.ttf','face.woff']) {
    assert.throws(()=>graphStyle(dir,css.replace('face.ttf',path)),{code:'BUILD'});
  }
  for (const text of [css+css,'@media screen {'+css+'}',css.replace('./face.ttf','https://example.org/f.ttf'),
    css.replace('Ahem','Other'),css.replace('Ahem',' Ahem'),css.replace('src:', 'font-weight:bold;src:'),
    css.replace('src:','src:'+'local("Ahem"),'),css.replace('src:','font-family:'),css.replace('truetype','woff2'),
    css.replace('font-family','font-family !important'),css.replace('font-face','font-\\66 ace'),'@import "a.css";']) {
    assert.throws(()=>graphStyle(dir,text),{code:'BUILD'},text);
  }
  const bad=Buffer.from(font);
  bad.writeUInt32BE(0xffffffff,20);
  for (const bytes of [Buffer.alloc(0),font.subarray(0,22),bad,png,Buffer.concat([font,Buffer.alloc(1048576)])]) {
    writeFileSync(join(dir,'face.ttf'),bytes);
    assert.throws(()=>graphStyle(dir,css),{code:'BUILD'});
  }
});

for (const bundler of ['vite','rspack']) {
  test(bundler+' 앱의 CSS→글꼴 참조와 웹 청크별 출력 및 내장 이미지 분석',async t=>{
    const dir=project(t);
    const {files,images,css:style,font:asset}=await compile(dir,'android','production',bundler,true,'document');
    const graph=snapshot(files,'android','demo','runtime',images,style,asset);
    const {resources}=graph.manifest;
    const id='spinon:///fonts/4168656d.ttf';
    assert.deepEqual(resources.filter(r=>r.kind==='font'),[{id,kind:'font',mediaType:'font/ttf',objectId:'sha256:'+digest(font)}]);
    assert.deepEqual(resources.find(r=>r.id==='app.css').references,[{kind:'asset-url',resourceId:id}]);
    assert.ok(!style.includes('@font-face') && style.includes('20px Ahem'));
    const [,objects]=JSON.parse(embeddedSource(graph).payload);
    assert.deepEqual(objects.find(([hash])=>hash===digest(font))[1],[font.toString('base64')]);
    for (const useFont of [true,false]) {
      const out=join(dir,useFont?'font':'plain');
      if (!useFont) writeFileSync(join(dir,'App.css'),'p {color:red}');
      const report=await buildWebChunks(dir,out,bundler);
      const load=name=>readFileSync(join(out,name));
      const data=JSON.parse(load(report.analysis));
      assert.equal(data.totals.font.bytes,useFont?font.length:0);
      assert.equal(data.totals.stylesheet.bytes,useFont?Buffer.byteLength(css):0);
      assert.equal(data.embedded.totals.stylesheet.contentBytes,useFont?0:13);
      assert.equal(data.embedded.totals.image.contentBytes,png.length);
      const image=data.embedded.files.find(file=>file.kind==='image');
      assert.match(image.owner,/^chunk-.*\.js$/);
      assert.equal(image.sha256,digest(load(image.owner).subarray(image.offset,image.offset+image.bytes)));
      assert.equal(data.totals.javascript.count,report.chunks);
      assert.equal(data.totals.sourceMap.count,report.chunks);
      for (const file of data.files) {
        assert.equal(load(file.name).length,file.bytes);
        assert.equal(digest(load(file.name)),file.sha256);
      }
    }
  });
}

test('주소 길이가 바뀌어도 뒤의 글꼴과 그림은 원문 위치에서 변환한다',t=>{
  const dir=project(t);
  writeFileSync(join(dir,'theme.css'),'p{color:blue}');
  const tail='\r\n'+css+'\np{background:url(icon.png)}';
  const normal=graphStyle(dir,'@import "./theme.css";'+tail);
  const {source,pictures}=normal.sheets.get('app.css');
  assert.equal(pictures.length,1);
  assert.ok(source.includes(normal.font.id) && source.includes(pictures[0].id));
  for (const prefix of ["@import 'theme.css';",'@import URL( "./theme.css" );']) {
    const data=graphStyle(dir,prefix+tail);
    const sheet=data.sheets.get('app.css');
    assert.equal(sheet.webSource,prefix+tail);
    assert.equal(sheet.source,source);
    assert.deepEqual(sheet.imports,['theme.css']);
    assert.deepEqual(sheet.pictures,pictures);
    assert.deepEqual(data.font,normal.font);
  }
});
