import assert from 'node:assert/strict';
import {digest} from '../../src/graph-files.mjs';
import {fontId,imageId} from '../asset-urls/fixture.mjs';
import {base,child,edit,mobileId,panel,project,styles,theme} from './fixture.mjs';

export {styles};
const paths=[theme,child,base,panel];
const ids=paths.map(mobileId);
const sha=bytes=>'sha256:'+digest(bytes);

export function checkSources(old,row){
  for(const key of ['both','module','import']){
    assert.equal(old[key].code,'BUILD');
    assert.equal(old[key].details.file,key==='import'?'App.css':'ui/panel/show.js');
  }
  assert.equal(old.root,'ok');
  checkOwners(row);
}

export function checkOwners(row,kind='dynamic'){
  const names=row.platform==='web'?styles:ids;
  assert.deepEqual(row.sources,paths.map((file,i)=>({file,resourceId:names[i]})));
  assert.equal(row.owners.length,1);
  const {imports,chunkId}=row.owners[0];
  assert.deepEqual(imports.map(r=>r.resourceId),[names[0],names[2],names[3]]);
  assert.deepEqual(imports.map(r=>r.file),['ui/panel/show.js',panel,'ui/panel/show.js']);
  assert.deepEqual(imports.map(r=>r.specifier),['./theme.css','../shared/card.module.css','./card.module.css']);
  const classes=imports[2].classes.icon.split(' ');
  assert.equal(classes.length,2);
  assert.notEqual(classes[0],classes[1]);
  assert.equal(classes[1],imports[1].classes.icon);
  if(row.platform==='web') assert.ok(row.files.includes(chunkId));
  else {
    assert.notEqual(chunkId,'app.js');
    assert.equal(row.manifest.chunks.find(c=>c.id===chunkId).kind,kind);
  }
}

export function checkStyles(m,lazy,resource){
  const [entry,type,shared,local]=ids;
  assert.deepEqual(lazy.resourceIds,[entry,shared,local]);
  assert.deepEqual(m.resources.filter(r=>r.kind==='stylesheet').map(r=>r.id),ids);
  assert.deepEqual(resource(entry).references,[{kind:'stylesheet-import',resourceId:type}]);
  assert.deepEqual(resource(type).references,[{kind:'asset-url',resourceId:fontId}]);
  assert.deepEqual(resource(shared).references,[{kind:'asset-url',resourceId:imageId}]);
  assert.equal(resource(local).references,undefined);
  const css=value=>Buffer.from(value.replace(/^@font-face[^}]*}/,'/* '+fontId+' */'));
  const before=css(project[child]),after=css(edit.bytes.toString());
  assert.equal(resource(entry).objectId,sha('@import "./'+type+'";\n'+project[theme].split('\n')[1]));
  assert.equal(resource(type).objectId,sha(before));
  return {id:type,before,after};
}
