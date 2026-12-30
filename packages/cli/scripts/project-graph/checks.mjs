import assert from 'node:assert/strict';
import {base,child,mobileId,panel,theme,webBase,webPanel} from '../style-folders/fixture.mjs';
import {face,fontId,image,imageId} from '../asset-urls/fixture.mjs';

const app='App.jsx',show='ui/panel/show.js';
const js=file=>({kind:'javascript',file});
const edge=(kind,chunkId)=>({kind,chunkId,specifier:'./'+chunkId});
export function checkGraph(graph,bundler,platform,lazy) {
  const web=platform==='web',rspack=bundler==='rspack';
  assert.match(lazy,rspack?/^chunk-2\.js$/:/^chunk-[\w-]+\.js$/);
  const stylesheet=file=>({kind:'stylesheet',file,
    resourceId:web?(file===panel?webPanel:file===base?webBase:file):mobileId(file)});
  const picture={kind:'image',file:image,resourceId:web?image:imageId};
  const font={kind:'font',file:face,resourceId:web?face:fontId};
  const modules=[app,'routes.js','title.ts',show,'unused.js'].map(file=>({
    file,outputChunkIds:file==='unused.js'?[]:[file===show?lazy:'app.js'],
  }));
  const imports=[
    [app,1,24,'static','react',{kind:'dependency',file:'vendor/react/index.js'}],
    [app,2,23,'static','./title',js('title.ts')],
    [app,3,8,'static','./title',js('title.ts')],
    [app,4,23,'static','./unused.js',js('unused.js')],
    [app,5,20,'static','./routes.js',js('routes.js')],
    [app,9,29,'dynamic','./title',js('title.ts')],
    [app,11,31,'dynamic','./'+show,js(show)],
    ['routes.js',1,30,'dynamic','./'+show,js(show)],
    [show,1,8,'static','./theme.css',stylesheet(theme)],
    [show,2,8,'static','./theme.css',stylesheet(theme)],
    [show,3,20,'static','./card.module.css',stylesheet(panel)],
    [show,4,21,'static','../../'+image,{...picture,resourceId:web?null:imageId}],
  ].map(([file,line,column,kind,specifier,target])=>({file,line,column,kind,specifier,target}));
  const styles=[
    [panel,27,'composes','../shared/card.module.css',stylesheet(base)],
    [child,35,'url','../../../'+face,font],
    [theme,9,'import','parts/theme.css',stylesheet(child)],
    [base,35,'url','../../'+image,picture],
  ].map(([file,column,kind,specifier,target])=>({
    file,resourceId:stylesheet(file).resourceId,imports:[{line:1,column,kind,specifier,target}],
  }));
  const runtime=rspack?[edge('static','0.js')]:[];
  const loader=web?[edge('static','spinon-styles.js')]:[];
  const chunks=[
    ...(rspack?[{id:'0.js',dependencies:[]}]:[]),
    {id:'app.js',dependencies:[...runtime,...loader,edge('dynamic',lazy)]},
    {id:lazy,dependencies:runtime},
    ...(web?[{id:'spinon-styles.js',dependencies:[]}]:[]),
  ];
  assert.deepEqual(graph,{modules,imports,styles,chunks});
}
