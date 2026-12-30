import assert from 'node:assert/strict';
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {preprocessCSS,resolveConfig} from 'vite';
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
  test(bundler+' 클래스와 경로 오류를 거부하고 모바일의 지연 모듈 바인딩을 보존한다',async t=>{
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
    save('App.jsx',"export default function App(){return <button onClick={()=>import('./src/part')}/>}");
    for (const platform of ['android','ios']) {
      const {deferredStyles}=await compile(root,platform,'production',bundler,true,'document');
      assert.deepEqual(deferredStyles[0].imports.map(s=>[s.file,s.resourceId]),
        [['src/part.jsx','spm-row.css'],['src/part.jsx','spm-card.css']]);
    }
    save('App.jsx',app);
    save('card.module.css','.card{}\n.featured{background:url(x.png)}');
    await assert.rejects(run(),e=>at('card.module.css',2)(e) && e.details.column===22);
  });
}

test('선언 순서와 중복, 간접 조합과 선택자 목록은 Vite의 내보내기를 따른다',async t=>{
  const {root,save}=setup(t);
  const file='card.module.css';
  const config=await resolveConfig({configFile:false,root,css:{modules:{generateScopedName:'spm_4_card_[local]'}}},'build');
  for (const css of [
    '.box{height:32px}.ink{color:green}.card{composes:box ink;margin-left:9px}.note{composes:card}',
    '.a{}.b{composes:a}.c{composes:b a}',
    '.a{}.b{composes:a}.c{composes:b;composes:a}',
    '.a{}.b,.c{composes:a}',
    '.a{}.b{composes:a}.b{color:red}.c{composes:b}',
    '.a{}\n.b{ /* 첫째 */ composes: a; color:blue; /* 둘째 */ content:"composes:a" }',
  ]) {
    save(file,css);
    const original=await preprocessCSS(css,join(root,file),config);
    const out=classModule(root,file,1048576);
    assert.deepEqual(out.classes,{...original.modules});
    assert.equal(out.originalBytes,Buffer.byteLength(css));
    assert.equal(out.source,original.code);
    const bindings=await import('data:text/javascript;base64,'+Buffer.from(out.js).toString('base64'));
    assert.deepEqual(bindings.default,out.classes);
    for (const [key,value] of Object.entries(out.classes)) assert.equal(bindings[key],value);
  }
});

test('조합의 출처와 순환, 중복 확장 크기를 선언 위치에서 검증한다',t=>{
  const {root,save}=setup(t);
  const file='card.module.css';
  const read=budget=>classModule(root,file,1048576,budget);
  for (const bad of [
    '.b{composes:b}', '.b{composes:c}.c{}', '.a{composes:a}', '.b:hover{composes:a}',
    '.b.c{composes:a}', '.b > .c{composes:a}', '.b{composes:a!important}', '.b{composes:global(a)}',
    '.b{composes:a from "./other.module.css"}', '.b{composes:a}.a{composes:b}',
    '.b{composes:absent}', '.b{compose-with:a}', '.b{composes:}', '.a,.b{composes:a}',
  ]) {
    save(file,'.a{}\n'+bad);
    assert.throws(()=>read(),at(file,2),bad);
  }
  save(file,'.a{}\n.b{composes:a}');
  const size=' spm_4_card_a'.length;
  assert.equal(read(size).compositionBytes,size);
  assert.throws(()=>read(size-1),e=>at(file,2)(e) && e.details.column===4);
  save(file,'.a0{}'+Array.from({length:24},(_,i)=>'.a'+(i+1)+'{composes:a'+i+' a'+i+'}').join(''));
  assert.throws(()=>read(),e=>at(file,1)(e) && e.message.includes('1 MiB'));
});

for (const bundler of ['vite','rspack']) {
  test(bundler+' 같은 파일의 조합 값만 JS로 보내고 CSS와 PNG 참조를 보존한다',async t=>{
    const {root,save}=setup(t);
    save('App.jsx',"import s,{featured} from './card.module.css';"+
      "export default function App(){return <div className={s.card}><div className={featured}/></div>}");
    save('tile.png',Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAF0lEQVR4nGP4z8DwHwwZGP7///+foQEAR0sIef1ucm8AAAAASUVORK5CYII=','base64'));
    const content=key=>'.base{height:12px;background:url("./tile.png")}.ink{color:red}'+
      '.card{composes:base ink;margin:1px}.featured{composes:'+key+';width:4px}';
    for (const platform of ['web','android','ios']) {
      const build=async key=>{
        save('card.module.css',content(key));
        const result=await compile(root,platform,'production',bundler,true,'document');
        const {classes,resourceId}=result.styleImports[0];
        assert.equal(classes.card,'spm_4_card_card spm_4_card_base spm_4_card_ink');
        assert.equal(classes.featured,'spm_4_card_featured '+classes[key]);
        assert.ok(result.files['app.js'].includes(classes.featured));
        if (platform==='web') {
          await webChunks(result);
          assert.ok(!result.files[resourceId].includes('composes'));
          return {style:result.files[resourceId],js:result.files['app.js']};
        }
        const {files,css,images,font,sheets}=result;
        const {manifest}=snapshot(files,platform,'dev.test','runtime:1',images,css,font,sheets);
        const sheet=manifest.resources.find(r=>r.id===resourceId);
        assert.deepEqual(sheet.references,[{kind:'asset-url',resourceId:[...images.keys()][0]}]);
        assert.ok(!sheets.get(resourceId).source.includes('composes'));
        return {style:sheet,js:files['app.js']};
      };
      const before=await build('card'),after=await build('base');
      assert.deepEqual(before.style,after.style);
      assert.notEqual(before.js,after.js);
    }
  });
}

test('두 모듈에서 펼친 이름과 composes 제거 전 입력을 각각 합산한다',async t=>{
  const {root,save}=setup(t);
  save('App.jsx',"import './card.module.css';import './row.module.css';export default function App(){return <p/>}");
  const run=()=>compile(root,'android','production','vite',true,'document');
  const many='.a0{}'+Array.from({length:14},(_,i)=>'.a'+(i+1)+'{composes:a'+i+' a'+i+'}').join('');
  save('card.module.css',many);
  save('row.module.css',many);
  const bytes=['card','row'].map(name=>classModule(root,name+'.module.css',1048576).compositionBytes);
  assert.ok(bytes[0]+bytes[1]>1048576);
  await assert.rejects(run(),e=>e.code==='BUILD' && e.message.includes('1 MiB'));
  const one='.a{}.b{composes:'+' '.repeat(524288)+'a}';
  save('card.module.css',one);
  save('row.module.css',one);
  await assert.rejects(run(),e=>e.code==='BUILD' && e.message.includes('1 MiB'));
});

test('괄호 안의 전역 이름은 그대로 두고 로컬 클래스만 내보낸다',async t=>{
  const {root,save}=setup(t);
  const file='card.module.css';
  const config=await resolveConfig({configFile:false,root,css:{modules:{generateScopedName:'spm_4_card_[local]'}}},'build');
  for (const css of [
    '.box :global(.tag){height:32px}:local(.ink):global(.active){color:green}',
    ':global(.frame) > :local(.tag){width:28px}',
    '.tag:global(.z),:local(.tag):global(.a){color:green}',
    '.a{}:local(.b){composes:a}',
    ':global(.a).b, .c :local(.d){}',
    ':local(.left) + :global(.right){}',
    ':global(.tag) :local(.tag):hover{content:":global(.raw)"}/* :local(.x) */',
  ]) {
    save(file,css);
    const vite=await preprocessCSS(css,join(root,file),config);
    const out=classModule(root,file,1048576);
    assert.deepEqual(out.classes,{...vite.modules});
    assert.equal(out.source,vite.code);
  }
  for (const bad of [':global(.a){}',':global(.a),.b{}','.b,:global(.a){}','.b :global .a{}',
    '.b :global(.a .c){}','.b :global(:local(.a)){}','.b :local(.a:hover){}',
    '.b:global(.a){composes:a}', '.b :global(.other){}.c{composes:other}',
    ':local(.default){}',':local(.__proto__){}',':local(.a .b){}']) {
    save(file,'.a{}\n'+bad);
    assert.throws(()=>classModule(root,file,1048576),at(file,2),bad);
  }
});

for (const bundler of ['vite','rspack']) {
  test(bundler+' 전역 이름과 같은 키의 모듈 바인딩을 구분하고 선택자를 같은 CSS로 보낸다',async t=>{
    const {root,save}=setup(t);
    save('App.jsx',"import s,{tag} from './card.module.css';export default function App(){"+
      "return <div className='tag'><div className={tag+' '+s.label}/></div>}");
    save('card.module.css',':global(.tag) > :local(.tag){color:red}.label:global(.open){width:32px}');
    const expected='.tag > .spm_4_card_tag{color:red}.spm_4_card_label.open{width:32px}';
    for (const platform of ['web','ios','android']) {
      const result=await compile(root,platform,'production',bundler,true,'document');
      const [{resourceId,classes}]=result.styleImports;
      assert.deepEqual(classes,{tag:'spm_4_card_tag',label:'spm_4_card_label'});
      if (platform==='web') {
        await webChunks(result);
        assert.equal(result.files[resourceId],expected);
      } else {
        const {css,files,font,images,sheets}=result;
        const graph=snapshot(files,platform,'dev.test','runtime:1',images,css,font,sheets);
        const item=graph.manifest.resources.find(r=>r.id===resourceId);
        assert.equal(graph.files.get(item.objectId).toString(),expected);
      }
    }
    save('App.jsx',"import {open} from './card.module.css';export default function App(){return <div className={open}/>}");
    await assert.rejects(compile(root,'web','production',bundler,true,'document'),at('App.jsx',1));
  });
}
