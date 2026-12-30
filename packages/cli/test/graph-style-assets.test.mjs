import assert from 'node:assert/strict';
import {existsSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {compile} from '../src/bundle.mjs';
import {graphStyle} from '../src/graph-font.mjs';
import {buildWebChunks,embeddedSource,snapshot,writeWebChunks} from '../src/graph.mjs';
import {developmentChunks,serveChunk} from '../src/dev-chunks.mjs';
import {digest} from '../src/graph-files.mjs';
import {changed,face,font,fontId,image,imageId,project,save,tile} from '../scripts/asset-urls/fixture.mjs';

function setup(t) {
  const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-style-paths-')));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  save(dir);
  return dir;
}

const withFace=value=>'@font-face {\r\n font-family:"Ahem";\r\n src: '+value+';\r\n}';
const withImage=value=>'div { background:url("'+value+'") }';

test('TTF의 필수 주소와 선택 형식 힌트의 표기만 달라지면 같은 객체를 사용한다',t=>{
  const root=setup(t);
  const canonical=graphStyle(root,withFace('url("./'+face+'") format("truetype")'));
  for(const prefix of ['./',''])for(const quote of ['',"'",'"']){
    for(const fn of ['url','UrL'])for(const space of ['','\t\n\r\f ']){
      for(const hint of ['',' format("truetype")'," FORMAT( 'truetype' )",' format(truetype)']){
        const css=withFace(fn+'('+space+quote+prefix+face+quote+space+')'+hint);
        const result=graphStyle(root,css);
        assert.deepEqual(result,canonical);
        assert.equal(result.font.name,face);
        assert.equal(result.font.id,fontId);
      }
    }
  }
  assert.throws(()=>graphStyle(root,withFace('url(assets/fonts/gone.ttf)')),err=>{
    assert.equal(err.code,'BUILD');
    assert.deepEqual(err.details,{file:'App.css',line:3,column:7,asset:'assets/fonts/gone.ttf'});
    return true;
  });
});

test('링크, 이탈, 의존성 폴더와 잘못된 주소를 그림과 글꼴 양쪽에서 거부한다',t=>{
  const dir=setup(t);
  const files={'tile.png':tile,'face.ttf':font};
  for(const folder of ['','node_modules','images/node_modules','images/panel'])save(join(dir,folder),files);
  symlinkSync(join(dir,'images'),join(dir,'alias'));
  symlinkSync(join(dir,'images/panel'),join(dir,'assets','alias'));
  symlinkSync(join(dir,image),join(dir,'images/panel/link.png'));
  symlinkSync(join(dir,face),join(dir,'images/panel/link.ttf'));
  const deny=css=>assert.throws(()=>graphStyle(dir,css),{code:'BUILD'},css);
  for(const prefix of ['alias/panel/','assets/alias/','images/../','images/./panel/','images//panel/',
    'images/panel/../../','././','node_modules/','images/node_modules/','https://example.net/','//','/',
    './images/panel/%2e%2e/','data:','file:','images\\panel\\']){
    deny(withImage(prefix+'tile.png'));
    deny(withFace('url("'+prefix+'face.ttf")'));
  }
  for(const tail of ['?key','#abc','+','/']){
    deny(withImage(image+tail));
    deny(withFace('url('+face+tail+')'));
  }
  deny(withImage('images/panel/link.png'));
  deny(withImage('Images/panel/tile.png'));
  deny(withFace('url(assets/fonts/FACE.ttf)'));
  save(dir,{'assets/fonts/FaceCopy.ttf':font});
  assert.equal(graphStyle(dir,withFace('url(assets/fonts/FaceCopy.ttf)')).font.name,'assets/fonts/FaceCopy.ttf');
  for(const value of ['url(images/panel/link.ttf)','url(/**/face.ttf)','url(face.ttf) format("woff")',
    'url(face.ttf),url(face.ttf)','url( face.ttf")','url("face.ttf\')','url( face.ttf)','url(face.ttf) local(Ahem)']){
    deny(withFace(value));
  }
});

for(const bundler of ['vite','rspack']){
  test(bundler+' 글꼴 오류는 지연 참조 앞에 추가한 행을 빼고 원본 위치를 가리킨다',async t=>{
    const dir=setup(t),asset='assets/fonts/not-here.ttf';
    const missing=withFace('url('+asset+')');
    const check=file=>assert.rejects(compile(dir,'web','production',bundler,true,'document'),err=>{
      assert.equal(err.code,'BUILD');
      assert.deepEqual(err.details,{file,line:3,column:7,asset});
      return true;
    });
    save(dir,{'type.css':missing});
    await check('type.css');
    save(dir,{'type.css':'p{color:red}','App.css':missing});
    await check('App.css');
  });

  test(bundler+' 웹에서 실제 파일 위치와 내용, 분석과 개발 서버의 허용 목록을 대조한다',async t=>{
    const dir=setup(t),out=join(dir,'dist');
    const report=await buildWebChunks(dir,out,bundler);
    const analysis=JSON.parse(readFileSync(join(out,'analysis.json')));
    const dev=await developmentChunks(dir,'web',bundler);
    const get=url=>serveChunk({url},(...args)=>args,dev,9);
    for(const [name,bytes,mime,kind] of [[image,tile,'image/png','image'],[face,font,'font/ttf','font']]){
      assert.deepEqual(readFileSync(join(out,name)),bytes);
      assert.deepEqual(get('/chunks/9/'+name),[bytes,mime]);
      const file=report.files.find(f=>f.name===name);
      assert.deepEqual(file,{name,bytes:bytes.length,sha256:digest(bytes)});
      assert.deepEqual(analysis.files.filter(f=>f.kind===kind),[{...file,kind}]);
      for(const url of ['/chunks/8/'+name,'/chunks/9/../'+name,'/chunks/9/'+name+'?q','/chunks/9/'+name.split('/').at(-1)]){
        assert.equal(get(url)[2],404);
      }
    }
    for(const name of ['theme.css','type.css'])assert.equal(readFileSync(join(out,name),'utf8'),project[name]);
    assert.ok(!existsSync(join(out,'app.css')));
    const result=await compile(dir,'web','production',bundler,true,'document');
    result.sheets.get('theme.css').pictures[0].name='../leak.png';
    await assert.rejects(writeWebChunks(result,join(dir,'bad'),undefined,performance.now()),{code:'BUILD'});
    assert.ok(!existsSync(join(dir,'leak.png'))&&!existsSync(join(dir,'bad')));
  });

  for(const platform of ['android','ios']){
    test(bundler+' '+platform+' 지연 스타일만 가진 글꼴과 공유 그림, 같은 이름의 다른 경로를 구분한다',async t=>{
      const dir=setup(t);
      const build=async()=>{
        const r=await compile(dir,platform,'production',bundler,true,'document');
        return snapshot(r.files,platform,'app','runtime',r.images,r.css,r.font,r.sheets,r.deferredStyles);
      };
      const first=await build();
      assert.ok(!first.manifest.resources.some(r=>r.id==='app.css'));
      assert.deepEqual(first.manifest.resources.find(r=>r.id==='type.css').references,[{kind:'asset-url',resourceId:fontId}]);
      assert.ok(embeddedSource(first).payload.includes(font.toString('base64')));
      save(dir,{'type.css':withFace('url("./'+face+'")')});
      const second=await build();
      assert.deepEqual(second.manifest.resources,first.manifest.resources);
      save(dir,{'panel.js':"import tile from './"+image+"';import cls from './panel.module.css';import './theme.css';export const title=tile+cls.icon;",
        'panel.module.css':'.icon{background:url('+image+'),url(./images/other/tile.png)}',
        'images/other/tile.png':changed});
      const graph=await build();
      const both=graph.manifest.resources.filter(r=>r.kind==='image');
      const other='spinon:///images/'+digest('images/other/tile.png')+'.png';
      assert.equal(both.length,2);
      assert.deepEqual(graph.files.get(both.find(r=>r.id===imageId).objectId),tile);
      assert.deepEqual(graph.files.get(both.find(r=>r.id===other).objectId),changed);
      const mod=graph.manifest.resources.find(r=>r.id.startsWith('spm-'));
      assert.deepEqual(mod.references.map(r=>r.resourceId),[imageId,other]);
      assert.ok(graph.manifest.chunks.some(c=>c.resourceIds.includes(imageId)));
      const dev=await developmentChunks(dir,platform,bundler);
      assert.equal(dev.report.files.filter(f=>f.name===imageId).length,1);
      assert.equal(dev.report.files.find(f=>f.name===fontId).sha256,digest(font));
    });
  }
}
