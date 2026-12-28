import assert from 'node:assert/strict';
import { mkdtempSync,rmSync,writeFileSync,readFileSync,mkdirSync,symlinkSync,realpathSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import test from 'node:test';
import { compile } from '../src/bundle.mjs';
import { snapshot,embeddedSource } from '../src/graph.mjs';
import { digest } from '../src/graph-files.mjs';
import { pngModules,prefix } from '../src/graph-png.mjs';

const png=size=>readFileSync(new URL('../../../assets/spinon-icon-'+size+'.png',import.meta.url));
function project(t) {
  const dir=realpathSync(mkdtempSync(join(tmpdir(),'spinon-graph-png-')));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const root=join(dir,'테스트');
  mkdirSync(root);
  return root;
}

for (const bundler of ['vite','rspack']) {
  test(bundler+' 지연 청크가 참조한 PNG만 교체하고 JS 바이트를 보존한다',async t=>{
    const root=project(t);
    writeFileSync(join(root,'App.jsx'),"export default function App(){return <button onClick={()=>import('./delayed.js')}>열기</button>}");
    writeFileSync(join(root,'delayed.js'),"import image from './로고.png'; export const logo=image;");
    const url=prefix+digest('로고.png')+'.png';
    async function build(data) {
      writeFileSync(join(root,'로고.png'),data);
      const {files,images}=await compile(root,'android','production',bundler,true,'document');
      const graph=snapshot(files,'android','dev.test','runtime:1',images);
      const {chunks,resources}=graph.manifest;
      const binary='sha256:'+digest(data);
      assert.deepEqual(resources.filter(r=>r.kind==='image'),[{id:url,kind:'image',mediaType:'image/png',objectId:binary}]);
      assert.deepEqual(graph.files.get(binary),data);
      const linked=chunks.filter(c=>c.resourceIds.includes(url));
      assert.equal(linked.length,1);
      assert.notEqual(linked[0].kind,'entry');
      assert.ok(files[linked[0].id].includes(url));
      assert.deepEqual(chunks.find(c=>c.kind==='entry').resourceIds,[]);
      const [,objects]=JSON.parse(embeddedSource(graph).payload);
      assert.deepEqual(objects.find(([id])=>id===digest(data)),[digest(data),[data.toString('base64')]]);
      assert.throws(()=>snapshot(files,'android','dev.test','runtime:1',new Map()),{code:'BUILD'});
      graph.files.get(binary)[0]^=1;
      assert.throws(()=>embeddedSource(graph),{code:'BUILD'});
      return [chunks,resources.filter(r=>r.kind==='javascript')];
    }
    assert.deepEqual(await build(png(192)),await build(png(1024)));
    const outside=join(root,'..','outer.png');
    writeFileSync(outside,png(192));
    symlinkSync(outside,join(root,'external.png'));
    for (const path of ['로고.png?raw','로고.png#x','external.png']) {
      writeFileSync(join(root,'delayed.js'),"import image from './"+path+"'; export const logo=image;");
      await assert.rejects(compile(root,'android','production',bundler,true,'document'),{code:'BUILD'});
    }
  });
}

test('PNG 경로 이탈·외부 링크·크기·형식 오류와 실행 중 변경을 거부한다',t=>{
  const root=project(t);
  const {load,files}=pngModules(root);
  const outside=join(root,'..','outer.png'),file=join(root,'ok.png');
  writeFileSync(outside,png(192));
  symlinkSync(outside,join(root,'link.png'));
  for (const path of [outside,join(root,'link.png'),file+'?raw',file+'#1']) {
    assert.throws(()=>load(path),{code:'BUILD'});
  }
  for (const data of [Buffer.alloc(0),Buffer.from('JPEG'),Buffer.concat([png(192),Buffer.alloc(1048576)])]) {
    writeFileSync(file,data);
    assert.throws(()=>load(file),{code:'BUILD'});
  }
  assert.equal(files.size,0);
  writeFileSync(file,png(192));
  assert.equal(load(file),load(file));
  assert.equal(files.size,1);
  writeFileSync(file,png(1024));
  assert.throws(()=>load(file),{code:'BUILD'});
});

for (const bundler of ['vite','rspack']) {
  test(bundler+' 문서 그래프에서 앱 CSS만 교체하고 셸·청크·PNG를 보존한다',async t=>{
    const root=project(t);
    writeFileSync(join(root,'App.jsx'),"import src from './image.png';export default function App(){return <img src={src} />}");
    writeFileSync(join(root,'image.png'),png(192));
    const ids=[];
    for (const source of ['','p {padding:28px} /* 한글 */\r\n','p {padding:44px} /* 한글 */\r\n']) {
      writeFileSync(join(root,'App.css'),source);
      const {files,shell,css,images}=await compile(root,'ios','production',bundler,true,'document');
      assert.equal(css,source);
      assert.ok(shell.includes('<style></style>'));
      const graph=snapshot(files,'ios','dev.test','runtime:1',images,css);
      const {resources,chunks}=graph.manifest;
      const styles=resources.filter(r=>r.kind==='stylesheet');
      assert.equal(styles.length,source?1:0);
      assert.equal(chunks.find(c=>c.kind==='entry').resourceIds.includes('app.css'),!!source);
      if (source) {
        assert.deepEqual(styles[0],{id:'app.css',kind:'stylesheet',mediaType:'text/css',objectId:'sha256:'+digest(source)});
        assert.deepEqual(graph.files.get(styles[0].objectId),Buffer.from(source));
        const [,objects]=JSON.parse(embeddedSource(graph).payload);
        assert.equal(objects.find(([id])=>id===digest(source))[1],source);
        ids.push({chunks,resources:resources.filter(r=>r.kind!=='stylesheet'),shell});
        graph.files.get(styles[0].objectId)[0]^=1;
        assert.throws(()=>embeddedSource(graph),{code:'BUILD'});
      } else {
        for(const invalid of ['</Style','\0','\ud800','가'.repeat(349526)]) {
          assert.throws(()=>snapshot(files,'ios','dev.test','runtime:1',images,invalid),{code:'BUILD'});
        }
      }
    }
    assert.deepEqual(ids[0],ids[1]);
    const web=await compile(root,'web','production',bundler,true,'document');
    assert.ok(web.shell.includes('padding:44px'));
    assert.ok(!('css' in web));
  });
}
