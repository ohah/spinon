// CLI에서 만든 React 그래프의 파일을 읽고 매번 발급하는 식별자만 분리한다.
import assert from 'node:assert/strict';
import {readFileSync,readdirSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../src/graph-files.mjs';

const [output,...paths]=process.argv.slice(2);
assert.equal(paths.length,6);
const rows=[];
for(const bundler of ['rspack','vite']){
  for(const layout of ['before','local','linked']){
    const dir=paths.shift();
    const read=file=>readFileSync(join(dir,file));
    const {snapshotId,...graph}=JSON.parse(read('manifest.json'));
    assert.equal(JSON.parse(read('analysis.json')).bundler,bundler);
    assert.equal(graph.target.platform,'android');
    assert.deepEqual(readdirSync(join(dir,'objects')).sort(),graph.objects.map(o=>o.id.slice(7)).sort());
    for(const {id,sizeBytes} of graph.objects){
      assert.match(id,/^sha256:[0-9a-f]{64}$/);
      const bytes=read('objects/'+id.slice(7));
      assert.equal(bytes.length,sizeBytes);
      assert.equal(id,'sha256:'+digest(bytes));
    }
    const maps=readdirSync(join(dir,'maps')).sort();
    assert.deepEqual(maps,graph.chunks.map(c=>c.id+'.map').sort());
    const files=Object.fromEntries(maps.map(f=>[f,digest(read('maps/'+f))]));
    rows.push({bundler,layout,snapshotId,apk:digest(read('Spinon.apk')),
      payload:{manifest:digest(JSON.stringify(graph)),objects:graph.objects,maps:files}});
  }
}
writeFileSync(output,JSON.stringify(rows,null,2)+'\n',{flag:'wx'});
