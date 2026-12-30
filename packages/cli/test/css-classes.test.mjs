import assert from 'node:assert/strict';
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {compile} from '../src/bundle.mjs';
import {classModule} from '../src/css-classes.mjs';
import {developmentChunks} from '../src/dev-chunks.mjs';
import {snapshot,webChunks} from '../src/graph.mjs';

const card='/* .card */\r\n.card { color: red }\r\n.featured { margin-left: 9px; content: ".card" }';
const app="import styles,{featured} from './card.module.css';\nimport {Row} from './src/part';\n"+
  "export default function App(){return <div className={styles.card+' '+featured}><Row/></div>}";
function setup(t) {
  const root=realpathSync(mkdtempSync(join(tmpdir(),'spinon-modules-')));
  t.after(()=>rmSync(root,{recursive:true,force:true}));
  const save=(file,source)=>writeFileSync(join(root,file),source);
  mkdirSync(join(root,'src'));
  save('App.jsx',app);
  save('card.module.css',card);
  save('row.module.css','.card { color: blue }');
  save('src/part.jsx',"import {card as row} from '../row.module.css';\n"+
    "import {featured} from '../card.module.css';\nexport function Row(){return <p className={row+' '+featured}/>}");
  return {root,save};
}
const at=(file,line)=>e=>e.code==='BUILD' && e.details.file===file &&
  (!line || e.details.line===line && e.details.column>0);

test('선택자만 바꾸고 공백·주석·문자열·선언은 보존하며 설치 위치가 달라도 같은 이름을 쓴다',t=>{
  const a=setup(t),b=setup(t);
  const read=dir=>classModule(dir,'card.module.css',1048576);
  const original=read(a.root);
  assert.deepEqual(original,read(b.root));
  assert.equal(original.source,'/* .card */\r\n.spm_4_card_card { color: red }\r\n'+
    '.spm_4_card_featured { margin-left: 9px; content: ".card" }');
  a.save('card.module.css','.title:hover, .title.active > .sub-item { margin: 0 }');
  assert.equal(read(a.root).source,'.spm_4_card_title:hover, .spm_4_card_title.spm_4_card_active > .spm_4_card_sub-item { margin: 0 }');
  for (const css of ['.a{composes:b}',':global(.a){}','.a{.b{color:red}}','.a[b]{}','div{}',
    '.default{}','.__proto__{}','.a{','@media screen{.a{}}','@import "./base.css"; .a{}',
    '/* empty */',Buffer.from([255])]) {
    a.save('card.module.css',css);
    assert.throws(()=>read(a.root),at('card.module.css'));
  }
  a.save('card.module.css','.x{}');
  assert.equal(read(a.root).classes.x,'spm_4_card_x');
  assert.throws(()=>classModule(a.root,'card.module.css',5),at('card.module.css'));
});

for (const bundler of ['vite','rspack']) {
  test(bundler+' 기본 객체와 이름별 바인딩을 각 모듈의 선택자와 연결한다',async t=>{
    const {root,save}=setup(t);
    save('App.css','p{color:red}');
    save('reset.css','p{margin:0}');
    save('App.jsx',"import './reset.css';\nimport './App.css';\n"+app);
    const web=await compile(root,'web','production',bundler,true,'document');
    const {styleImports}=await webChunks(web);
    const order=['reset.css','spinon-entry.css','spm-card.css','spm-row.css'];
    assert.deepEqual(styleImports.map(s=>s.resourceId),order);
    const [,,one,two]=styleImports;
    assert.deepEqual(one.classes,{card:'spm_4_card_card',featured:'spm_4_card_featured'});
    assert.deepEqual(two.classes,{card:'spm_3_row_card'});
    assert.deepEqual([one.file,one.line,two.file,two.line],['App.jsx',3,'src/part.jsx',1]);
    for (const platform of ['ios','android']) {
      const {files,images,css,font,sheets,styleImports:imports}=await compile(root,platform,'production',bundler,true,'document');
      assert.deepEqual(imports,styleImports);
      const {manifest}=snapshot(files,platform,'example','dev',images,css,font,sheets);
      const entry=manifest.resources.find(r=>r.id==='app.css');
      assert.deepEqual(entry.references,order.map(resourceId=>({kind:'stylesheet-import',resourceId})));
      for (const {resourceId,classes} of [one,two]) {
        assert.equal(sheets.get(resourceId).source,web.files[resourceId]);
        for (const name of Object.values(classes)) {
          assert.ok(files['app.js'].includes(name));
          assert.ok(web.files[resourceId].includes('.'+name));
        }
      }
      assert.ok(!Object.values(files).some(data=>data.includes(root)));
    }
    for (const target of ['web','android','ios']) {
      save('card.module.css',card);
      const first=await developmentChunks(root,target,bundler);
      save('card.module.css',card.replace('9px','27px'));
      const second=await developmentChunks(root,target,bundler);
      assert.deepEqual(first.report.styleImports,second.report.styleImports);
      assert.deepEqual(first.report.files.map(f=>f.name),second.report.files.map(f=>f.name));
      assert.deepEqual(second.report.files.filter((f,i)=>f.sha256!==first.report.files[i].sha256).map(f=>f.name),['spm-card.css']);
    }
  });
  test(bundler+' 잘못된 클래스와 경로, 생성 이름 충돌, 지연 모듈을 거부한다',async t=>{
    const {root,save}=setup(t);
    const run=()=>compile(root,'web','production',bundler,true,'document');
    symlinkSync(join(root,'card.module.css'),join(root,'link.module.css'));
    save('spm-card.css','.card{color:blue}');
    for (const source of ["import {absent} from './card.module.css'","import './spm-card.css';import './card.module.css'",
      "import styles from './card.module.css?raw'","import '../card.module.css'","import './link.module.css'",
      "import('./card.module.css')","import styles from './spm-card.css'"]) {
      save('App.jsx','\n'+source+';\nexport default function App(){return <p/>}');
      await assert.rejects(run(),at('App.jsx',2));
    }
    save('App.jsx',"export const load=()=>import('./src/part');export default function App(){return <p/>}");
    await assert.rejects(run(),at('src/part.jsx'));
    save('App.jsx',app);
    save('card.module.css','.card{}\n.featured{background:url(x.png)}');
    await assert.rejects(run(),e=>at('card.module.css',2)(e) && e.details.column===22);
  });
}
