import assert from 'node:assert/strict';
import {existsSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {compile} from '../src/bundle.mjs';
import {classModules} from '../src/css-classes.mjs';
import {developmentChunks,serveChunk} from '../src/dev-chunks.mjs';
import {graphStyle} from '../src/graph-font.mjs';
import {snapshot,writeWebChunks} from '../src/graph.mjs';
import {base,child,mobileId,panel,project,save,theme,webBase,webPanel} from '../scripts/style-folders/fixture.mjs';
import {face,font,fontId,image,imageId,tile} from '../scripts/asset-urls/fixture.mjs';

function setup(t){
  const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-sheet-tree-')));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  save(dir);
  return dir;
}

const app=imports=>imports+'\nexport default function App(){return <div/>}';
const load=(dir,bundler,platform='web')=>compile(dir,platform,'production',bundler,true,'document');
const fileOf=result=>Object.fromEntries(result.styleSources.map(s=>[s.file,s.resourceId]));
const error={code:'BUILD'};

test('실제 선언한 파일에서만 상위 이동을 허용하고 CSS와 자원의 우회·순환·링크를 거부한다',t=>{
  const dir=setup(t);
  const read=path=>graphStyle(dir,'@import url("'+path+'");');
  const sub='ui/panel/start.css',top='ui/start.css';
  save(dir,{[sub]:"@import '../start.css';div{background:url(../../"+image+")}",[top]:'p{color:red}'});
  const graph=read(sub);
  assert.equal(graph.css,'@import "./'+mobileId(sub)+'";');
  assert.deepEqual(graph.sheets.get(mobileId(sub)).imports,[mobileId(top)]);
  assert.match(graph.sheets.get(mobileId(sub)).source,/spinon:\/\/\/images\//);
  symlinkSync(join(dir,'ui'),join(dir,'link'));
  symlinkSync(join(dir,'ui/panel'),join(dir,'ui','alias'));
  symlinkSync(join(dir,sub),join(dir,'ui','bad.css'));
  save(dir,{'ui/node_modules/start.css':'p{}','ui/broken.css':Buffer.from([255]),'ui/empty.css':''});
  for(const path of ['ui/alias/start.css','link/start.css','ui/bad.css','UI/start.css','ui//start.css',
    'ui/./start.css','ui/panel/../start.css','ui/node_modules/start.css','ui/broken.css','ui/empty.css',
    './ui/../ui/start.css','ui/%73tart.css','/ui/start.css','ui/start.css?x','ui/start.css#x']){
    assert.throws(()=>read(path),error,path);
  }
  for(const bad of ['@import "./panel/start.css";','@import "../ui/start.css";','@import "../../ui/start.css";',
    'p{background:url(../../'+image+')}','@font-face{font-family:"Ahem";src:url(../../'+face+')}']){
    save(dir,{[top]:bad});
    assert.throws(()=>read(sub),error,bad);
  }
  save(dir,{[top]:'\r\n  @import "../ui/gone.css";'});
  assert.throws(()=>read(sub),e=>{
    assert.equal(e.code,'BUILD');
    assert.deepEqual(e.details,{file:'ui/gone.css',importer:{file:top,line:2,column:3}});
    return true;
  });
});

test('원본 한도와 긴 모바일 이름으로 변환한 합계, 깊이와 옛 루트 이름을 따로 대조한다',t=>{
  const dir=setup(t);
  const entry='@import "ui/1.css";';
  const read=()=>graphStyle(dir,entry);
  const bytes=1048576-('@import "./'+mobileId('ui/1.css')+'";').length;
  save(dir,{'ui/1.css':'p{}'.padEnd(bytes)});
  assert.equal(read().sheets.size,2);
  save(dir,{'ui/1.css':'p{}'.padEnd(bytes+1)});
  assert.throws(read,error);
  for(let i=1;i<=31;i++) save(dir,{['ui/'+i+'.css']:i===31?'p{}':'@import "./'+(i+1)+'.css";'});
  assert.equal(read().sheets.size,32);
  save(dir,{'ui/31.css':'@import "../ok.css";','ok.css':'p{}'});
  assert.throws(read,error);
  assert.equal(graphStyle(dir,'@import "./ok.css";').css,'@import "./ok.css";');
});

test('다른 폴더의 동명 클래스 순환과 서로 다른 파일 이름의 경로 오류를 원본에서 구분한다',t=>{
  const dir=setup(t);
  const load=()=>classModules(dir).load(panel);
  const first=load().classes.icon.split(' ');
  assert.equal(first.length,2);
  assert.notEqual(first[0],first[1]);
  assert.equal(first[1],classModules(dir).load(base).classes.icon);
  for(const request of ['../panel/card.module.css','../../../ui/panel/card.module.css','../shared/card.module.css',
    '../shared//card.module.css','./../panel/card.module.css','./card.module.css?raw']){
    save(dir,{[base]:'.icon{\n composes:icon from "'+request+'"}'});
    assert.throws(load,e=>e.code==='BUILD' && e.details.file===base && e.details.line===2);
  }
});

for(const bundler of ['vite','rspack']){
  test(bundler+' 웹 파일과 개발 서버가 같은 하위 주소를 제공하며 임의의 출력 경로를 거부한다',async t=>{
    const dir=setup(t),out=join(dir,'out');
    const report=await writeWebChunks(await load(dir,bundler),out,undefined,performance.now());
    assert.deepEqual(fileOf(report),{[theme]:theme,[child]:child,[base]:webBase,[panel]:webPanel});
    const dev=await developmentChunks(dir,'web',bundler);
    assert.deepEqual(dev.report.styleSources,report.styleSources);
    assert.deepEqual(report.deferredStyles[0].imports.map(r=>r.resourceId),[theme,webBase,webPanel]);
    const get=url=>serveChunk({url},(...args)=>args,dev,23);
    for(const name of [theme,child,webBase,webPanel,image,face]){
      const body=readFileSync(join(out,name));
      const file=get('/chunks/23/'+name);
      assert.deepEqual(Buffer.from(file[0]),body);
      if(name.endsWith('.css'))assert.equal(file[1],'text/css');
      if(project[name])assert.deepEqual(body,Buffer.from(project[name]));
      assert.equal(get('/chunks/22/'+name)[2],404);
      assert.equal(get('/chunks/23/'+name.split('/').at(-1))[2],404);
    }
    assert.ok(!existsSync(join(out,'app.css')));
    const tampered=await load(dir,bundler);
    tampered.sheets.set('../leak.css',{source:'p{}'});
    await assert.rejects(writeWebChunks(tampered,join(dir,'bad'),undefined,performance.now()),error);
    assert.ok(!existsSync(join(dir,'leak.css'))&&!existsSync(join(dir,'bad')));
  });

  test(bundler+' 중첩 JS와 App.css가 해석한 파일을 구분하고 동등한 정적 경로는 한 번만 넣는다',async t=>{
    const dir=setup(t);
    save(dir,{'App.jsx':app("import './ui/panel/other.js'"),
      'ui/panel/other.js':"import '../shared/tone.css';import '../../ui/shared/tone.css';import './tone.css';",
      'ui/shared/tone.css':'p{color:red}','ui/panel/tone.css':'p{color:green}',
      'App.css':'@import "./ui/root.css";','ui/root.css':'p{color:blue}'});
    for(const platform of ['web','android','ios']){
      const r=await load(dir,bundler,platform);
      const sources=['ui/shared/tone.css','ui/panel/tone.css','ui/root.css'];
      const ids=platform==='web'?sources:sources.map(mobileId);
      assert.deepEqual(r.styleSources,sources.map((file,i)=>({file,resourceId:ids[i]})));
      assert.deepEqual(r.styleImports.map(x=>x.resourceId),ids.slice(0,2));
      assert.deepEqual(r.sheets.get('app.css').imports,ids);
      assert.deepEqual(ids.map(id=>r.sheets.get(id).source),['p{color:red}','p{color:green}','p{color:blue}']);
    }
  });

  test(bundler+' 원본 위치, 링크, 이름 충돌과 원본 밖의 주소를 구분한다',async t=>{
    const dir=setup(t);
    save(dir,{[base]:'.icon{composes:box from "./box.module.css";\r\n  background:url(../../images/no.png)}',
      'ui/shared/box.module.css':'.box{display:block}'});
    await assert.rejects(load(dir,bundler),e=>{
      assert.equal(e.code,'BUILD');
      assert.deepEqual(e.details,{file:base,line:2,column:14});
      return true;
    });
    save(dir,{[base]:project[base],[child]:'@font-face{font-family:"Ahem";\n src:url(../../absent.ttf)}'});
    await assert.rejects(load(dir,bundler),e=>e.code==='BUILD' && e.details.file===child &&
      e.details.line===2 && e.details.column===6 && e.details.asset==='ui/absent.ttf');
    save(dir,{[child]:project[child],'App.css':'\n@import "ui/absent.css";'});
    await assert.rejects(load(dir,bundler),e=>{
      assert.equal(e.code,'BUILD');
      assert.deepEqual(e.details,{file:'ui/absent.css',importer:{file:'App.css',line:2,column:1}});
      return true;
    });
    save(dir,{'App.css':'',[webPanel]:'p{}',[mobileId(panel)]:'p{}'});
    symlinkSync(join(dir,'ui/panel'),join(dir,'ui/link'));
    for(const request of ['ui/link/theme.css','ui/link/card.module.css','ui/panel/../../ui/panel/theme.css']){
      save(dir,{'App.jsx':app("import './"+request+"'")});
      await assert.rejects(load(dir,bundler),e=>e.code==='BUILD' && e.details.file==='App.jsx' && e.details.column===8);
    }
    for(const [platform,name] of [['web',webPanel],['ios',mobileId(panel)]]){
      save(dir,{'App.jsx':app("import './"+panel+"';import './"+name+"'")});
      await assert.rejects(load(dir,bundler,platform),error);
    }
  });

  for(const platform of ['android','ios']){
    test(bundler+' '+platform+' 경로별 모바일 이름과 참조, 조합, 변경 파일의 범위를 확인한다',async t=>{
      const dir=setup(t);
      const files=[theme,child,base,panel],ids=files.map(mobileId);
      async function build(){
        const r=await load(dir,bundler,platform);
        assert.deepEqual(fileOf(r),Object.fromEntries(files.map((file,i)=>[file,ids[i]])));
        const {imports}=r.deferredStyles[0];
        assert.deepEqual(imports.map(x=>x.resourceId),[ids[0],ids[2],ids[3]]);
        assert.deepEqual(imports.map(x=>x.specifier),['./theme.css','../shared/card.module.css','./card.module.css']);
        assert.equal(imports[1].file,panel);
        assert.equal(imports[1].column,project[panel].indexOf('"')+1);
        const [local,shared]=imports[2].classes.icon.split(' ');
        assert.notEqual(local,shared);
        assert.equal(shared,imports[1].classes.icon);
        const graph=snapshot(r.files,platform,'app','runtime',r.images,r.css,r.font,r.sheets,r.deferredStyles);
        const resources=graph.manifest.resources;
        const asset=id=>graph.files.get(resources.find(x=>x.id===id).objectId);
        assert.deepEqual(asset(imageId),tile);
        assert.deepEqual(asset(fontId),font);
        assert.equal(asset(ids[0]).toString(),'@import "./'+ids[1]+'";\n'+project[theme].split('\n')[1]);
        assert.ok(asset(ids[2]).toString().includes('.'+shared+'{'));
        assert.ok(asset(ids[3]).toString().includes('.'+local+'{'));
        const styles=resources.filter(x=>x.kind==='stylesheet');
        assert.deepEqual(styles.map(x=>x.id),ids);
        assert.deepEqual(styles.map(x=>x.references?.map(y=>y.resourceId)??[]),[[ids[1]],[fontId],[imageId],[]]);
        return Object.fromEntries(resources.map(x=>[x.id,x.objectId]));
      }
      const old=await build();
      save(dir,{[base]:project[base].replace('width:48px','width:47px')});
      const next=await build();
      assert.deepEqual(Object.keys(next),Object.keys(old));
      assert.deepEqual(Object.keys(next).filter(id=>old[id]!==next[id]),[ids[2]]);
      const dev=await developmentChunks(dir,platform,bundler);
      assert.deepEqual(dev.report.styleSources,files.map((file,i)=>({file,resourceId:ids[i]})));
    });
  }
}
