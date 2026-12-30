import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {createInterface} from 'node:readline';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {rspack} from '@rspack/core';
import {build} from 'vite';
import {spinonRspack,spinonVite} from '../plugins.mjs';
import {compile} from '../src/bundle.mjs';
import {projectInfo} from '../src/common.mjs';
import {developmentChunks} from '../src/dev-chunks.mjs';
import {featureBindings,featureDependencies,graphFeatures} from '../src/feature-entries.mjs';
import {embeddedSource,snapshot,webChunks,writeGraph} from '../src/graph.mjs';
import {config,feature,runtimeId,save} from '../scripts/feature-entries/fixture.mjs';
import {base,child,mobileId,panel,theme} from '../scripts/style-folders/fixture.mjs';
import {fontId,imageId} from '../scripts/asset-urls/fixture.mjs';

function setup(t) {
  const root=realpathSync(mkdtempSync(join(tmpdir(),'spinon-features-')));
  t.after(()=>rmSync(root,{recursive:true,force:true}));
  save(root);
  return root;
}
const load=(root,bundler,platform='web')=>compile(root,platform,'production',bundler,true,'document');
const mobile=r=>snapshot(r.files,r.platform,'dev.spinon.styles',runtimeId,r.images,r.css,r.font,r.sheets,r.deferredStyles,r.featureEntries);
const home={id:'main',entryChunkId:'app.js'};
const buildError={code:'BUILD'};
const app=body=>body+'\nexport default function App(){return <p/>}';

test('기능 ID와 실제 파일, 예약 진입점, 링크와 앱 형식을 확인한다',t=>{
  const root=setup(t);
  symlinkSync(join(root,'ui'),join(root,'alias'));
  symlinkSync(join(root,feature.entrySourceKey),join(root,'linked.js'));
  const expect=value=>{
    save(root,{'spinon.json':value});
    assert.throws(()=>projectInfo(root),{code:'PROJECT'});
  };
  for (const id of ['',null,'x\tname',' a','b ','main','한'.repeat(1366),'\ud800'])expect(config([{...feature,id}]));
  for (const entrySourceKey of ['../app.js','./App.jsx','App.jsx','ui//panel/show.js','ui/../App.jsx',
    'alias/panel/show.js','linked.js','node_modules/mod.js','ui/panel/show.js?q','ui/panel/Show.js','unknown.js',theme]){
    expect(config([{...feature,entrySourceKey}]));
  }
  save(root,{'second.js':'export const value=2'});
  expect(config([feature,{...feature,entrySourceKey:'second.js'}]));
  for(const entries of [null,{},[null],[{...feature,label:'기능'}],[feature,{...feature,id:'alias'}],
    [feature,{...feature,entrySourceKey:'App.jsx'}]])expect(config(entries));
  expect(JSON.stringify({schemaVersion:1,entry:'App.jsx',featureEntries:[feature]}));
  save(root,{'spinon.json':config()});
  assert.deepEqual(projectInfo(root).featureEntries,[feature]);
});

test('소스의 다중 소속과 합쳐진 기능, 최종 ESM에 사라졌거나 정적으로도 쓰인 대상은 거부한다',()=>{
  const root=tmpdir(),first=join(root,feature.entrySourceKey),other=join(root,'extra.js');
  const list=[feature,{id:'extra',entrySourceKey:'extra.js'}],dynamic=new Map([['app',[first,other]]]);
  for(const outputs of [[],['app.js'],['x.js','y.js'],['x.js']]){
    const owners=new Map([[first,outputs],[other,['x.js']]]);
    assert.throws(()=>featureBindings(root,list,dynamic,new Map(),owners),buildError);
  }
  const defs=[{...feature,entryChunkId:'x.js'}];
  const chunks=dependencies=>[{id:'app.js',dependencies},{id:'x.js',dependencies:[]}];
  for(const edges of [[],[{kind:'static',chunkId:'x.js'}],[{kind:'dynamic',chunkId:'x.js'},{kind:'static',chunkId:'x.js'}]]){
    assert.throws(()=>graphFeatures(chunks(edges),defs),buildError);
  }
});

test('기능마다 공유 자원은 한 번만 세고 다른 분기와 순환을 구별한다',()=>{
  const unit=(id,next,assets=[])=>({id,javascriptResourceId:id,resourceIds:assets,dependencies:next.map(chunkId=>({chunkId}))});
  const chunks=[unit('app.js',['a','b']),unit('a',['shared'],['a.css']),unit('b',['shared']),unit('shared',['shared'],['theme.css'])];
  const features=[home,{id:'feed',entryChunkId:'a'},{id:'edit',entryChunkId:'b'}];
  const resources=['app.js','a','b','shared','theme.css','a.css','face.ttf','icon.png'].map(id=>({id}));
  resources[4].references=[{resourceId:'face.ttf'}];
  resources[5].references=[{resourceId:'theme.css'},{resourceId:'icon.png'}];
  const [all,feed,edit]=featureDependencies({features,chunks,resources});
  assert.deepEqual(all.resourceIds,resources.map(r=>r.id).sort());
  assert.deepEqual(feed.resourceIds,['a','a.css','face.ttf','icon.png','shared','theme.css']);
  assert.deepEqual(edit.resourceIds,['b','face.ttf','shared','theme.css']);
  assert.throws(()=>featureDependencies({features,chunks,resources:resources.slice(0,-1)}),buildError);
});

for(const bundler of ['vite','rspack']) {
  test(bundler+' 개발 중 기능 이름만 바꿔도 갱신하고 오류가 나면 마지막 정상 세대를 유지한다',async t=>{
    const root=setup(t);
    const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
    const child=spawn(process.execPath,[cli,'dev','--chunks','--project',root,'--platform','web','--bundler',bundler,'--json'],
      {stdio:['ignore','pipe','inherit']});
    const exit=once(child,'exit');
    try{
      const events=[];
      createInterface({input:child.stdout}).on('line',line=>events.push(JSON.parse(line).data));
      const wait=async(type,generation)=>{
        for(let i=0;i<500;i++){
          const event=events.find(e=>e?.type===type && e.generation===generation);
          if(event)return event;
          if(child.exitCode!==null)break;
          await sleep(60);
        }
        assert.fail(JSON.stringify({type,generation,events}));
      };
      const {url}=await wait('ready',1);
      const first=await wait('built',1);
      const page=async()=>await (await fetch(url)).text();
      const update=id=>save(root,{'spinon.json':config([{...feature,id}])});
      assert.match(await page(),/\/chunks\/1\/app\.js/);
      update('changed');
      assert.equal((await wait('reloaded',2)).sha256,first.sha256);
      const good=await page();
      assert.match(good,/\/chunks\/2\/app\.js/);
      update('main');
      assert.equal((await wait('build-error',2)).code,'PROJECT');
      assert.equal(await page(),good);
      update('restored');
      assert.equal((await wait('reloaded',3)).sha256,first.sha256);
      assert.match(await page(),/\/chunks\/3\/app\.js/);
    }finally{
      if(child.exitCode===null && child.signalCode===null)child.kill('SIGTERM');
      await exit;
    }
  });

  test(bundler+' 독립 플러그인은 출력 직전에 변경한 기능을 이전 코드와 섞지 않는다',async t=>{
    const project=setup(t),vite=bundler==='vite';
    const plan=await (vite?spinonVite:spinonRspack)({project});
    const result=await (vite?build(plan.config):new Promise((resolve,reject)=>
      rspack(plan.config,(error,value)=>error?reject(error):resolve(value))));
    save(project,{'spinon.json':config([{...feature,id:'changed'}])});
    const out=join(project,'out');
    const report=await plan.write(result,out);
    assert.deepEqual(report.featureEntries,[{...feature,entryChunkId:report.deferredStyles[0].chunkId}]);
    assert.deepEqual(report.featureDependencies.map(f=>f.id),['main','panel']);
    assert.deepEqual(JSON.parse(readFileSync(join(out,'report.json'))),report);
  });

  test(bundler+' CSS가 없는 중첩 기능의 소스·의존성·분리된 형제와 시작점은 독립적이다',async t=>{
    const root=setup(t);
    const sources=['left','right','deep'].map(id=>({id,entrySourceKey:id+'.js'}));
    save(root,{'spinon.json':config(sources),'App.jsx':app("export const go=()=>import('./left.js');export const next=()=>import('./right.js');").replace('<p/>','<button onClick={()=>{go();next()}}/>'),
      'left.js':"export const child=()=>import('./deep.js')",'right.js':"export const name='right'",'deep.js':"export const data=42"});
    for(const platform of ['web','android']){
      const r=await load(root,bundler,platform);
      const [left,right,deep]=r.featureEntries.map(f=>f.entryChunkId);
      const result=platform==='web'?(await webChunks(r)).featureDependencies:featureDependencies(mobile(r).manifest);
      assert.deepEqual(result.map(f=>f.id),['main','left','right','deep']);
      assert.ok(result[1].chunkIds.includes(deep));
      assert.ok(!result[1].chunkIds.includes(right) && !result[2].chunkIds.includes(left));
      assert.ok(!result[3].chunkIds.includes(left));
    }
  });

  test(bundler+' 정적·미사용 모듈을 기능 진입점으로 등록하지 않는다',async t=>{
    const root=setup(t);
    for(const source of [app(''),app("import './ui/panel/show.js'"),
      app("import './ui/panel/show.js'").replace('<p/>',"<button onClick={()=>import('./ui/panel/show.js')}/>")]){
      save(root,{'App.jsx':source});
      await assert.rejects(load(root,bundler),e=>e.code==='BUILD' && e.details.file===feature.entrySourceKey);
    }
  });

  for(const platform of ['web','android','ios']){
    test(bundler+' '+platform+' 기능의 소스와 실제 청크, 하위 스타일·이미지·폰트와 개발 보고를 대조한다',async t=>{
      const root=setup(t);
      const r=await load(root,bundler,platform);
      const entryChunkId=r.deferredStyles[0].chunkId;
      assert.deepEqual(r.featureEntries,[{...feature,entryChunkId}]);
      let dependencies;
      if(platform==='web'){
        const report=await webChunks(r);
        dependencies=report.featureDependencies;
        assert.deepEqual(dependencies[1].resourceIds,[entryChunkId,'images/panel/tile.png','assets/fonts/face.ttf',
          theme,child,'ui/shared/spm-card.css','ui/panel/spm-card.css'].sort());
      }else{
        const graph=mobile(r);
        const {manifest}=graph;
        assert.deepEqual(manifest.features,[home,{id:'panel',entryChunkId}]);
        const start=manifest.chunks.find(c=>c.id==='app.js');
        assert.deepEqual(start.resourceIds,[]);
        assert.ok(start.dependencies.some(d=>d.kind==='dynamic' && d.chunkId===entryChunkId));
        const owner=manifest.chunks.find(c=>c.id===entryChunkId);
        assert.equal(owner.kind,'entry');
        assert.deepEqual(owner.resourceIds,[theme,base,panel].map(mobileId));
        const dir=join(root,'out');
        const report=await writeGraph(r,dir,'dev.spinon.styles',runtimeId,undefined,performance.now());
        assert.deepEqual(JSON.parse(readFileSync(join(dir,'manifest.json'))).features,manifest.features);
        dependencies=report.featureDependencies;
        assert.deepEqual(dependencies,featureDependencies(manifest));
        assert.deepEqual(dependencies[1].resourceIds,[entryChunkId,imageId,fontId,...[theme,child,base,panel].map(mobileId)].sort());
        assert.ok(embeddedSource(graph).payload.includes('panel'));
      }
      assert.deepEqual(dependencies.map(d=>d.id),['main','panel']);
      assert.ok(dependencies[0].resourceIds.includes('app.js') && dependencies[0].resourceIds.includes(entryChunkId));
      const dev=await developmentChunks(root,platform,bundler);
      assert.deepEqual(dev.report.featureEntries,r.featureEntries);
      assert.deepEqual(dev.report.featureDependencies,dependencies);
      save(root,{'spinon.json':config([])});
      const legacy=await load(root,bundler,platform);
      assert.equal(legacy.featureEntries,undefined);
      if(platform==='web'){
        await webChunks(legacy);
        assert.deepEqual(legacy.files,r.files);
      }else{
        const {manifest}=mobile(legacy);
        assert.deepEqual(manifest.features,[home]);
        assert.deepEqual(manifest.resources,mobile(r).manifest.resources);
        assert.equal(manifest.chunks.find(c=>c.id===entryChunkId).kind,'dynamic');
      }
    });
  }
}
