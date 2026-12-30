import assert from 'node:assert/strict';
import {mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {join,basename} from 'node:path';
import {tmpdir} from 'node:os';
import test from 'node:test';
import {preprocessCSS,resolveConfig} from 'vite';
import {compile} from '../src/bundle.mjs';
import {classModules} from '../src/css-classes.mjs';
import {snapshot,webChunks} from '../src/graph.mjs';
import {developmentChunks} from '../src/dev-chunks.mjs';

const card='card.module.css',base='base.module.css',theme='theme.module.css';
const app="import {card} from './card.module.css';export default function App(){return <div className={card}/>}";
const style='.card{\n  composes:row from "./theme.module.css";\n  composes:ink from "./base.module.css";\n}';
function project(t) {
  const root=realpathSync(mkdtempSync(join(tmpdir(),'spinon-files-')));
  t.after(()=>rmSync(root,{recursive:true,force:true}));
  const save=(name,text)=>writeFileSync(join(root,name),text);
  save('App.jsx',app);
  save(base,'.box{height:32px}.ink{color:green}');
  save(theme,'.row{composes:box from "./base.module.css";margin-left:9px}');
  save(card,style);
  return {root,save};
}

test('같은 파일 키와 다른 파일 키를 구분하고 Vite와 같은 목록으로 내보낸다',async t=>{
  const {root,save}=project(t);
  const config=await resolveConfig({root,configFile:false,css:{modules:{generateScopedName:(key,file)=>{
    const name=basename(file,'.module.css');
    return 'spm_'+name.length+'_'+name+'_'+key;
  }}}},'build');
  for (const css of [style,'.card{composes:box ink from "./base.module.css";color:red}',
    ".card{composes:row from './theme.module.css'}",
    '.card{composes:box from "./base.module.css";composes:row from "./theme.module.css"}',
    '.box{composes:box from "./base.module.css"}.card{composes:box}']) {
    save(card,css);
    const registry=classModules(root);
    const result=registry.load(card);
    const vite=await preprocessCSS(css,join(root,card),config);
    assert.deepEqual(result.classes,{...vite.modules});
    assert.equal(result.classes.ink,undefined);
    assert.equal(registry.load(card),result);
    assert.ok(!result.source.includes('composes'));
  }
});

test('링크, 순환, 빠진 이름과 외부 파일, 중첩한 조합 한도를 진단한다',t=>{
  const {root,save}=project(t);
  symlinkSync(join(root,base),join(root,'link.module.css'));
  for (const file of ['../base.module.css','./link.module.css','./absent.module.css','/base.module.css',
    './base.module.css#x','./card.module.css','https://example.test/base.module.css']) {
    save(card,'.card{\n  composes:box from "'+file+'";\n}');
    assert.throws(()=>classModules(root).load(card),e=>e.code==='BUILD' && e.details.file===card && e.details.line===2);
  }
  save(card,'.card{composes:constructor from "./base.module.css"}');
  assert.throws(()=>classModules(root).load(card),{code:'BUILD'});
  save(card,style);
  save(base,'.box{composes:card from "./card.module.css"}');
  assert.throws(()=>classModules(root).load(card),e=>e.details.file===base && e.message.includes('순환'));
  for (let i=0;i<31;i++) save('a'+i+'.module.css','.a{composes:a from "./a'+(i+1)+'.module.css"}');
  save('a31.module.css','.a{color:red}');
  const chain=()=>classModules(root).load('a0.module.css');
  assert.throws(chain,e=>e.code==='BUILD' && e.message.includes('32개'));
  save('a30.module.css','.a{color:red}');
  assert.equal(chain().classes.a.split(' ').length,31);
  assert.throws(()=>classModules(root,1048576,100).load('a0.module.css'),e=>e.code==='BUILD' && e.message.includes('1 MiB'));
});

for (const bundler of ['vite','rspack']) {
  test(bundler+' 간접 조합에 든 배경 그림은 원본 스타일 한 곳에서 참조한다',async t=>{
    const {root,save}=project(t);
    const tile=Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAF0lEQVR4nGP4z8DwHwwZGP7///+foQEAR0sIef1ucm8AAAAASUVORK5CYII=','base64');
    save('tile.png',tile);
    save(base,'.box{height:32px;background-image:url("./tile.png")}.ink{color:green}');
    const web=await compile(root,'web','production',bundler,true,'document');
    await webChunks(web);
    assert.deepEqual(web.files['tile.png'],tile);
    assert.ok(web.files['spm-base.css'].includes('url("./tile.png")'));
    for (const platform of ['android','ios']) {
      const {files,images,css,font,sheets}=await compile(root,platform,'production',bundler,true,'document');
      const {manifest}=snapshot(files,platform,'dev.test','runtime:1',images,css,font,sheets);
      const png=manifest.resources.filter(r=>r.kind==='image');
      assert.equal(png.length,1);
      const owners=manifest.resources.flatMap(r=>(r.references??[]).filter(e=>e.kind==='asset-url')
        .map(e=>[r.id,e.resourceId]));
      assert.deepEqual(owners,[['spm-base.css',png[0].id]]);
      assert.ok(sheets.get('spm-base.css').source.includes(png[0].id));
    }
  });

  test(bundler+' 간접 조합을 자식부터 한 번 적용하고 원본 CSS의 참조 위치를 기록한다',async t=>{
    const {root,save}=project(t);
    save('App.jsx',app+"\nimport './base.module.css';");
    const order=['spm-base.css','spm-theme.css','spm-card.css'];
    for (const platform of ['web','android','ios']) {
      const result=await compile(root,platform,'production',bundler,true,'document');
      const {files,css,font,sheets,images,styleImports:imports}=result;
      assert.deepEqual(imports.map(r=>r.resourceId),order);
      assert.deepEqual(imports.map(r=>r.file),[theme,card,'App.jsx']);
      assert.deepEqual([imports[1].line,imports[1].column,imports[1].specifier],[2,21,'./theme.module.css']);
      assert.equal(imports[2].classes.card,'spm_4_card_card spm_5_theme_row spm_4_base_box spm_4_base_ink');
      assert.ok(files['app.js'].includes(imports[2].classes.card));
      if (platform==='web') {
        await webChunks(result);
        assert.equal(files['app.css'],order.map(id=>'@import "./'+id+'";\n').join(''));
        for (const id of order) assert.ok(!files[id].includes('composes'));
      } else {
        const {manifest}=snapshot(files,platform,'dev.test','runtime:1',images,css,font,sheets);
        assert.deepEqual(manifest.resources.find(r=>r.id==='app.css').references.map(edge=>edge.resourceId),order);
      }
    }
    const first=await developmentChunks(root,'android',bundler);
    save(base,'.box{height:20px}.ink{color:green}');
    const next=await developmentChunks(root,'android',bundler);
    assert.deepEqual(next.report.files.filter((r,i)=>r.sha256!==first.report.files[i].sha256).map(r=>r.name),[order[0]]);
    save('App.jsx',app.replace('{card}','{ink}'));
    await assert.rejects(compile(root,'web','production',bundler,true,'document'),{code:'BUILD'});
    save('App.jsx',app);
    save(base,'.box{color:blue}');
    await assert.rejects(compile(root,'ios','production',bundler,true,'document'),
      e=>e.code==='BUILD' && e.details.file===card && e.details.line===3);
  });
}
