import assert from 'node:assert/strict';
import {mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {compile} from '../src/bundle.mjs';
import {developmentChunks,serveChunk} from '../src/dev-chunks.mjs';
import {buildWebChunks,snapshot} from '../src/graph.mjs';
import {digest} from '../src/graph-files.mjs';
import {graphStyle} from '../src/graph-font.mjs';
import {prefix} from '../src/graph-png.mjs';

const tile=Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAF0lEQVR4nGP4z8DwHwwZGP7///+foQEAR0sIef1ucm8AAAAASUVORK5CYII=','base64');
const imageId=prefix+digest('tile.png')+'.png';
const link={kind:'asset-url',resourceId:imageId};
const style='.tile{background-image:url("./tile.png"),url(\'./tile.png\')}';
function project(t) {
  const root=realpathSync(mkdtempSync(join(tmpdir(),'spinon-background-')));
  t.after(()=>rmSync(root,{recursive:true,force:true}));
  const save=(file,source)=>writeFileSync(join(root,file),source);
  save('App.jsx',"export default function App(){return <div className='tile'/>}");
  save('App.css',style);
  save('tile.png',tile);
  return {root,save};
}

test('루트 스타일의 PNG 표기에서 함수명, 빈칸과 따옴표만 달라도 같은 자원이 된다',t=>{
  const {root,save}=project(t);
  const build=token=>graphStyle(root,'.tile{background-image:'+token+'}');
  const normal='url("'+imageId+'")';
  for (const name of ['tile.png','./tile.png']) for (const quote of ['',"'",'"']) {
    for (const space of ['',' ','\r\n\t\f']) for (const fn of ['url','URL','uRl']) {
      const token=fn+'('+space+quote+name+quote+space+')';
      const {sheets}=build(token);
      const {source,webSource,pictures}=sheets.get('app.css');
      assert.equal(source,'.tile{background-image:'+normal+'}');
      assert.equal(webSource,'.tile{background-image:'+token+'}');
      assert.deepEqual(pictures.map(p=>p.id),[imageId]);
    }
  }
  const name='a'.repeat(64);
  save(name+'.png',tile);
  save(name+'b.png',tile);
  assert.equal(build('URL('+name+'.png)').sheets.get('app.css').pictures[0].name,name+'.png');
  assert.throws(()=>build('URL('+name+'b.png)'),{code:'BUILD'});
  assert.throws(()=>graphStyle(root,'.tile{\n  background:url(missing.png)}'),
    e=>e.code==='BUILD' && e.details.file==='App.css' && e.details.line===2 && e.details.column===14);
});

for (const bundler of ['vite','rspack']) {
  test(bundler+' CSS Modules와 가져온 스타일은 PNG 주소 표기만 바뀌면 모바일 자원을 모두 재사용한다',async t=>{
    const {root,save}=project(t);
    save('App.jsx',"import s from './card.module.css';export default function App(){return <div className={s.tile}/>}");
    save('App.css','@import "./child.css";');
    async function build(platform,token) {
      save('child.css','p{background-image:'+token+'}');
      save('card.module.css','.tile{background:'+token+' no-repeat}');
      const {files,images,css,font,sheets}=await compile(root,platform,'production',bundler,true,'document');
      const {manifest}=snapshot(files,platform,'dev.test','runtime:1',images,css,font,sheets);
      for (const key of ['child.css','spm-card.css']) {
        const sheet=sheets.get(key);
        assert.ok(sheet.webSource.includes(token));
        assert.ok(sheet.source.includes('url("'+imageId+'")'));
        assert.deepEqual(manifest.resources.find(r=>r.id===key).references,[link]);
      }
      assert.equal(manifest.resources.filter(r=>r.kind==='image').length,1);
      return manifest.resources;
    }
    for (const platform of ['android','ios']) {
      const before=await build(platform,'url("./tile.png")');
      assert.deepEqual(await build(platform,'UrL(\n tile.png\t)'),before);
    }
    for (const [suffix,line,column] of [
      ['.featured{composes:\ntile;background:url(missing.png)}',3,17],
      [':local(.featured){composes:tile;\n  background:URL( "./missing.png" )}',3,14],
      ['.featured{background:url(tile.png),\n   url(./missing.png)}',3,4],
      ['.featured{background:url(tile.png),url(missing.png)}',2,36],
    ]) {
      save('card.module.css','.tile{background:url(tile.png)}\n'+suffix);
      await assert.rejects(compile(root,'web','production',bundler,true,'document'),
        e=>e.code==='BUILD' && e.details.file==='card.module.css' &&
          e.details.line===line && e.details.column===column,suffix);
    }
  });

  test(bundler+' 웹 배경은 원문 옆에 딱 한 번 저장하고 개발 서버가 PNG로 응답한다',async t=>{
    const {root}=project(t);
    const out=join(root,'out');
    await buildWebChunks(root,out,bundler);
    const read=file=>readFileSync(join(out,file));
    assert.deepEqual(read('tile.png'),tile);
    assert.equal(String(read('app.css')),style);
    assert.match(String(read('index.html')),/href="\.\/app.css"/);
    assert.deepEqual(JSON.parse(read('analysis.json')).totals.image,{count:1,bytes:tile.length});
    const dev=await developmentChunks(root,'web',bundler);
    const get=url=>serveChunk({url},(...args)=>args,dev,42);
    assert.deepEqual(get('/chunks/42/tile.png'),[tile,'image/png']);
    assert.equal(get('/chunks/41/tile.png')[2],404);
  });

  for (const platform of ['android','ios']) {
    test(bundler+' '+platform+' 중첩한 스타일의 PNG만 바꾸면 코드와 스타일을 재사용한다',async t=>{
      const {root,save}=project(t);
      save('App.css','@import "./base.css";');
      save('base.css','@import "./part.css";'+style);
      save('part.css','p{background: red url("./tile.png") no-repeat}');
      async function build() {
        const {files,images,css,font,sheets}=await compile(root,platform,'production',bundler,true,'document');
        assert.throws(()=>snapshot(files,platform,'dev.test','runtime:1',new Map(),css,font,sheets),{code:'BUILD'});
        const {manifest}=snapshot(files,platform,'dev.test','runtime:1',images,css,font,sheets);
        assert.deepEqual(manifest.chunks.find(c=>c.kind==='entry').resourceIds,['app.css']);
        assert.deepEqual(manifest.resources.filter(r=>r.kind==='image').map(r=>r.id),[imageId]);
        assert.deepEqual(manifest.resources.find(r=>r.id==='part.css').references,[link]);
        assert.deepEqual(manifest.resources.find(r=>r.id==='base.css').references,
          [{kind:'stylesheet-import',resourceId:'part.css'},link]);
        assert.equal(sheets.get('base.css').source.split('url("'+imageId+'")').length,3);
        return manifest.resources;
      }
      const before=await build();
      save('tile.png',Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAF0lEQVR4nGNwYGD4D4YMDP/////P0AAAOpwHumPVg4gAAAAASUVORK5CYII=','base64'));
      const after=await build();
      assert.deepEqual(after.filter((r,i)=>r.objectId!==before[i].objectId).map(r=>r.id),[imageId]);
    });
  }

  test(bundler+' 같은 그림을 CSS Modules와 JS가 사용하고 로컬 글꼴을 함께 넣는다',async t=>{
    const {root,save}=project(t);
    save('App.css','@font-face{font-family:"Ahem";src:url("./Ahem.ttf") format("truetype")}');
    save('Ahem.ttf',readFileSync(new URL('../../../tests/fixtures/resources/c15/Ahem.ttf',import.meta.url)));
    save('card.module.css',style);
    save('App.jsx',"import s from './card.module.css';import img from './tile.png';"+
      "export default function App(){return <div className={s.tile}><img src={img}/></div>}");
    const {files,images,css,font,sheets}=await compile(root,'ios','production',bundler,true,'document');
    const {manifest}=snapshot(files,'ios','dev.test','runtime:1',images,css,font,sheets);
    assert.equal(images.size,1);
    assert.equal(manifest.resources.filter(r=>r.kind==='image').length,1);
    assert.deepEqual(manifest.chunks.find(c=>c.kind==='entry').resourceIds,['app.css',imageId]);
    const owner=[...sheets.values()].find(s=>s.pictures);
    assert.ok(owner.source.includes('.spm_4_card_tile') && owner.source.includes(imageId));
    assert.ok(manifest.resources.find(r=>r.id===font.owner).references.some(edge=>edge.resourceId===font.id));
    const dev=await developmentChunks(root,'android',bundler);
    assert.equal(dev.report.files.filter(f=>f.name===imageId).length,1);
  });
}

test('CSS 주소는 로컬 배경 선언에만 허용하고 경로와 파일, 변환 후 크기를 검증한다',t=>{
  const {root,save}=project(t);
  symlinkSync(join(root,'tile.png'),join(root,'link.png'));
  save('bad.png','wrong');
  save('big.png',Buffer.concat([tile,Buffer.alloc(1048576)]));
  const deny=css=>assert.throws(()=>graphStyle(root,css),{code:'BUILD'});
  for (const path of ['https://example.test/a.png','../tile.png','./tile.png?v=2','./tile.png#x',
    './missing.png','./bad.png','./big.png','./link.png',imageId,'./Tile.png']) {
    deny('p{background:url("'+path+'")}');
  }
  for (const value of ['cursor:url("./tile.png")','background:otherurl("./tile.png")',
    'background:/* url("./tile.png") */ red','background:url(./tile .png)','background:앞url(tile.png)',
    'background:#url(tile.png)','background:uRl(/**/tile.png)','background:url(./tile.png/**/)',
    'background:url(\u00a0tile.png)','background:url( tile.PNG )','background:url(./Tile.png)',
    'background:url(./nested/tile.png)','background:url(./tile.png?x)','background:url(//host/tile.png)',
    'background:url(../tile.png)','background:url(./link.png)','background:url(./big.png)',
    'background:url("tile.png\')','background:url(\\74ile.png)','background:url (tile.png)','--var:url("./tile.png")']) {
    deny('p{'+value+'}');
  }
  deny(style+' '.repeat(1048576-style.length));
});
