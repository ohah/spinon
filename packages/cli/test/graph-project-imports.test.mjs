import assert from 'node:assert/strict';
import {mkdtempSync,readFileSync,realpathSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {rspack} from '@rspack/core';
import {build} from 'vite';
import {spinonRspack,spinonVite} from '../plugins.mjs';
import {developmentChunks} from '../src/dev-chunks.mjs';
import {projectGraph,projectSources} from '../src/project-graph.mjs';
import {base,panel} from '../scripts/style-folders/fixture.mjs';
import {broken,save,runtimeId} from '../scripts/project-graph/fixture.mjs';
import {checkGraph} from '../scripts/project-graph/checks.mjs';

const basic={'spinon.json':JSON.stringify({schemaVersion:1,entry:'App.jsx',renderer:'document'})};
const cycle={
  'App.jsx':"import {go} from './a';export default function App(){return <button onClick={go}>Hi</button>}",
  'a.js':"export const go=()=>import('./b')",
  'b.js':"import {go} from './a';export const f=()=>go()",
};
function setup(t,files){
  const project=realpathSync(mkdtempSync(join(tmpdir(),'spinon-project-')));
  t.after(()=>rmSync(project,{recursive:true,force:true}));
  save(project,files);
  return project;
}
const compile=(vite,config)=>vite?build(config):new Promise((resolve,reject)=>
  rspack(config,(error,value)=>error?reject(error):resolve(value)));
const load=async (project,bundler)=>(await developmentChunks(project,'web',bundler)).report.projectGraph;

for(const bundler of ['vite','rspack']){
  const vite=bundler==='vite';
  for(const platform of ['web','android','ios']){
    const web=platform==='web';
    test(bundler+' '+platform+' 독립 빌드에서 원본과 출력의 중복·제거·변경을 구분한다',async t=>{
      const project=setup(t);
      const plan=await (vite?spinonVite:spinonRspack)({project,platform,
        ...(!web && {applicationId:'dev.spinon.styles',runtimeId})});
      const result=await compile(vite,plan.config);
      save(project,{...broken,[base]:'.icon{background:red}'});
      const out=join(project,'out'),report=await plan.write(result,out);
      checkGraph(report.projectGraph,bundler,platform,report.featureEntries[0].entryChunkId);
      const read=name=>JSON.parse(readFileSync(join(out,name)));
      if(web)assert.deepEqual(read('report.json').projectGraph,report.projectGraph);
      else assert.ok(!Object.hasOwn(read('manifest.json'),'projectGraph'));
      await assert.rejects(developmentChunks(project,platform,bundler),{
        code:'BUILD',details:{file:'routes.js',line:2,column:30,kind:'dynamic'},
      });
    });

    test(bundler+' '+platform+' 순환 참조와 실제 진입 파일의 지도를 대조한다',async t=>{
      const project=setup(t,{...basic,...cycle});
      const {files,report}=await developmentChunks(project,platform,bundler);
      const {imports,modules,chunks}=report.projectGraph;
      assert.deepEqual(imports.map(r=>[r.file,r.kind,r.target.file]),[
        ['App.jsx','static','a.js'],['a.js','dynamic','b.js'],['b.js','static','a.js'],
      ]);
      assert.deepEqual(chunks.map(c=>c.id),Object.keys(files).filter(name=>name.endsWith('.js')).sort());
      assert.deepEqual(modules[0].outputChunkIds,[vite?'app.js':'0.js']);
      const map=JSON.parse(files['app.js.map']);
      if(vite)assert.ok(map.sources.includes('App.jsx'));
      else {
        assert.deepEqual(map.sources,['spinon/rspack-entry.js']);
        assert.equal(files['app.js'],'import "./0.js";\n\n');
        assert.deepEqual(map.sourcesContent,[files['app.js']]);
        assert.ok(map.mappings);
        assert.deepEqual(chunks.find(c=>c.id==='app.js').dependencies,
          [{kind:'static',specifier:'./0.js',chunkId:'0.js'}]);
      }
    });
  }

  test(bundler+' 재내보내기·require·타입·삭제한 분기·쿼리의 해석 범위를 확인한다',async t=>{
    const project=setup(t,{...basic,
      'App.jsx':"import {a,b} from './sub'\nexport default function App(){return <p>{a+b}</p>}",
      'sub.js':"export {a} from './a'; export * from './b'",
      'a.js':'export const a=1','b.js':'export const b=2',
    });
    const rows=async()=> (await load(project,bundler)).imports.map(r=>[r.file,r.column,r.kind,r.target?.file]);
    assert.deepEqual(await rows(),[['App.jsx',19,'static','sub.js'],['sub.js',17,'static','a.js'],['sub.js',38,'static','b.js']]);
    save(project,{...basic,'App.jsx':"const a=require('./a');export default function App(){return <p>{a.a}</p>}"});
    assert.deepEqual(await rows(),[['App.jsx',17,'require','a.js']]);
    save(project,{...basic,'App.jsx':"import {a} from './mixed';export default function App(){return <p>{a}</p>}",
      'mixed.ts':"import type {Z} from './type.ts';import {X} from './type.ts';export const a:X=1;",
      'type.ts':'export type X=number'});
    assert.deepEqual(await rows(),[['App.jsx',17,'static','mixed.ts'],['mixed.ts',50,'static',undefined]]);
    save(project,{...basic,'App.jsx':"if(false) import('./gone');export default function App(){return <p/>}"});
    assert.deepEqual(await rows(),[['App.jsx',18,'dynamic',undefined]]);
    save(project,{...basic,'App.jsx':"import {a} from './a.js?name=private';export default function App(){return <p>{a}</p>}"});
    const graph=await load(project,bundler);
    assert.deepEqual(graph.modules.map(m=>m.file),['App.jsx']);
    assert.equal(graph.imports[0].specifier,null);
    assert.equal(graph.imports[0].target,null);
    assert.doesNotMatch(JSON.stringify(graph),/private/);
    save(project,{...basic,'App.jsx':"import './test';export default function App(){return <p/>}",
      'test.js':"// hello\r\nimport './missing'"});
    await assert.rejects(load(project,bundler),{code:'BUILD',details:{file:'test.js',line:2,column:8,kind:'static'}});
  });

  test(bundler+' CSS 조합과 URL의 모든 위치를 원본 좌표로 보존한다',async t=>{
    const project=setup(t,{
      [panel]:'.icon{composes: icon from "../shared/card.module.css";\r\ncomposes: icon from "../shared/card.module.css";height:48px}',
      [base]:'.icon{background-image:url(../../images/panel/tile.png);background-image:url(../../images/panel/tile.png)}',
    });
    const {styles}=await load(project,bundler);
    const positions=file=>styles.find(s=>s.file===file).imports.map(i=>[i.kind,i.line,i.column]);
    assert.deepEqual(positions(panel),[['composes',1,27],['composes',2,21]]);
    assert.deepEqual(positions(base),[['url',1,24],['url',1,74]]);
    save(project,{...basic,'App.jsx':"import './theme.css';export default function App(){return <div/>}",
      'theme.css':'div{height:30px}','App.css':'/* 🐣 */\r\nbody{background-image:url(images/panel/tile.png)}'});
    const root=await load(project,bundler);
    assert.deepEqual(root.styles[0].imports.map(i=>[i.kind,i.line,i.column]),[['url',2,23]]);
    save(project,{...basic,'App.jsx':'export default function App(){return <div/>}','App.css':'body{height:40px}'});
    assert.deepEqual((await load(project,bundler)).styles,[{file:'App.css',resourceId:null,imports:[]}]);
  });
}

test('Rspack의 원본 지도 누락과 수정한 진입 코드에는 가상 지도를 만들지 않는다',async t=>{
  for(const change of ['authored','target','entry']){
    const project=setup(t,{...basic,...(change==='authored'?{'App.jsx':'export default function App(){return <p/>}'}:cycle)});
    const {config,write}=await spinonRspack({project});
    let touched=false;
    config.plugins.push({apply(compiler){
      compiler.hooks.thisCompilation.tap('test',c=>{
        c.hooks.processAssets.tap({name:'test',stage:rspack.Compilation.PROCESS_ASSETS_STAGE_REPORT-1},assets=>{
          if(change==='entry'){
            c.updateAsset('app.js',new rspack.sources.RawSource(assets['app.js'].source()+'run();'));
          }else{
            const id=change==='authored'?'app.js.map':'0.js.map';
            assert.ok(assets[id]);
            c.deleteAsset(id);
          }
          touched=true;
        });
      });
    }});
    const result=await compile(false,config);
    assert.ok(touched);
    await assert.rejects(write(result,join(project,'out')),{code:'BUILD',message:/소스맵/});
  }
});

test('Vite에서 같은 지정자가 다른 대상이 되면 원본을 추측하지 않는다',async t=>{
  const project=setup(t,{...basic,
    'App.jsx':"import {go} from './choice';export default function App(){return <button onClick={()=>import('./choice')}>{go}</button>}",
    'choice.js':"export const go=1",'other.js':"export const go=2"});
  const {config,write}=await spinonVite({project});
  config.plugins.push({name:'test',enforce:'pre',resolveId(id,_,options){
    if(id==='./choice')return join(project,options.kind==='dynamic-import'?'other.js':'choice.js');
  }});
  const result=await compile(true,config);
  await assert.rejects(write(result,join(project,'out')),{code:'BUILD',message:/해석 대상/});
});

test('Rspack의 서로 다른 해석 대상과 사라진 출력은 거부한다',()=>{
  const root=tmpdir(),file='App.jsx',request='./choice',resource=join(root,file);
  const trace=projectSources(root),record=trace.source(file);
  for(const type of ['ImportExpression','ImportDeclaration']){
    record(request,{type},{loc:{start:{line:1,column:5}}});
  }
  trace.rspackModules([{resource,dependencies:[{request,type:'esm import'}],blocks:[
    {dependencies:[{request,type:'import()'}],blocks:[]},
  ]}],{getModule:dep=>({resource:join(root,dep.type==='import()'?'other.js':'choice.js')})});
  assert.throws(()=>trace.read(),{code:'BUILD',message:/해석 대상/});
  const input={modules:[{file,outputChunkIds:['missing.js']}],imports:[],styles:[]};
  assert.throws(()=>projectGraph(input,[],new Set()),{code:'BUILD',message:/소속 청크/});
  input.modules=[];
  input.styles=[{file:'App.css',imports:[{target:{resourceId:'missing.css'},line:1,column:9}]}];
  assert.throws(()=>projectGraph(input,[],new Set()),{code:'BUILD',message:/스타일이 참조/});
});
