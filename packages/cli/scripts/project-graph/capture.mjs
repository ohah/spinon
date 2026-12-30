import assert from 'node:assert/strict';
import {mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {compile} from '../../src/bundle.mjs';
import {digest} from '../../src/graph-files.mjs';
import {writeGraph,writeWebChunks} from '../../src/graph.mjs';
import {broken,project,runtimeId,save} from './fixture.mjs';

const destination=process.argv[2];
const matrix=[];
for(const bundler of ['vite','rspack'])for(const platform of ['web','android','ios']){
  const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-graph-')));
  try{
    const root=join(dir,'app'),out=join(dir,'build');
    save(root);
    const load=()=>compile(root,platform,'production',bundler,true,'document');
    const start=performance.now(),built=await load();
    const web=platform==='web';
    const report=web?await writeWebChunks(built,out,undefined,start):
      await writeGraph(built,out,'dev.spinon.styles',runtimeId,undefined,start);
    const read=name=>JSON.parse(readFileSync(join(out,name)));
    let artifacts;
    if(web){
      assert.deepEqual(read('report.json'),report);
      artifacts=Object.fromEntries(report.files.map(({name,sha256})=>{
        assert.equal(digest(readFileSync(join(out,name))),sha256);
        return [name,sha256];
      }));
    }else{
      const {snapshotId,...graph}=read('manifest.json');
      assert.equal(snapshotId,report.snapshotId);
      for(const object of graph.objects){
        const bytes=readFileSync(join(out,'objects',object.id.slice(7)));
        assert.equal(bytes.length,object.sizeBytes);
        assert.equal('sha256:'+digest(bytes),object.id);
      }
      artifacts=graph;
    }
    save(root,broken);
    let missing;
    try{await load();}
    catch({code,details}){
      const {file,line,column}=details;
      missing={code,file,line,column};
    }
    assert.equal(missing?.code,'BUILD');
    matrix.push({bundler,platform,artifacts,missing,projectGraph:report.projectGraph??null});
    console.log(bundler,platform,JSON.stringify(missing));
  }finally{
    rmSync(dir,{recursive:true,force:true});
  }
}
const input=Object.fromEntries(Object.entries(project).map(([name,bytes])=>[name,digest(bytes)]));
const output=JSON.stringify({input,matrix},null,2)+'\n';
assert.doesNotMatch(output,/\/Users\/|\/private\/|\/tmp\/|[A-Za-z]:\\\\/);
writeFileSync(destination,output,{flag:'wx'});
