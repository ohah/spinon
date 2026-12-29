import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';

const dir=process.argv[2];
const load=file=>readFileSync(join(dir,file));
const json=name=>JSON.parse(load(name+'.json'));
const rows=json('builds');
const systems={web:/HeadlessChrome\/159\./,android:/^17$/,ios:/^iOS 26\.2$/};
assert.equal(rows.length,24);
for(const [platform,version] of Object.entries(systems)){
  const web=platform==='web';
  const {device,report}=json(platform+'-build');
  assert.match(device.version,version);
  assert.deepEqual([report.platform,report.mode,report.bundler,report.framework,report.renderer],
    [platform,'production','rspack','vue','document']);
  for(const mode of ['development','production']){
    const select=(revision,order)=>{
      const found=rows.filter(r=>r.revision===revision&&r.order===order&&r.platform===platform&&r.mode===mode);
      assert.equal(found.length,1);
      const {files,modules,diagnostics}=found[0];
      assert.deepEqual(files.map(f=>f.name),['app.js','app.js.map',web?'index.html':'shell.html']);
      for(const f of files){
        assert.match(f.sha256,/^[a-f0-9]{64}$/);
        assert.ok(Number.isSafeInteger(f.bytes)&&f.bytes>0);
      }
      assert.deepEqual(diagnostics,[]);
      for(const id of ['App.vue','부분/Panel.vue','부분/value.js'])assert.ok(modules.includes(id));
      assert.ok(modules.some(id=>id.startsWith('vendor/@vue/runtime-core/')));
      return {files,modules};
    };
    const a=select('before','a'),z=select('before','z');
    for(const i of [0,1])assert.notEqual(a.files[i].sha256,z.files[i].sha256);
    assert.deepEqual(a.files[2],z.files[2]);
    const after=select('after','a');
    assert.deepEqual(after,select('after','z'));
    assert.deepEqual(after.files,a.files);
    assert.deepEqual(after.modules,a.modules.toSorted());
    assert.deepEqual(after.modules,z.modules.toSorted());
    if(mode==='production'){
      assert.deepEqual(report.files,after.files);
      assert.deepEqual(report.modules,after.modules);
    }
  }
  for(let n=0;n<3;n++){
    const name=platform+'-'+n,tree=json(name);
    const label='선택 원본 '+n;
    assert.ok(tree.some(row=>row.label==='수량 선택'));
    const buttons=tree.filter(row=>row.tag==='button'||row.role?.endsWith('Button'));
    assert.equal(buttons.length,1);
    const [button]=buttons;
    assert.equal(button.label,label);
    assert.ok(button.enabled&&button.frame.width>0&&button.frame.height>0);
    assert.equal(load(name+'.png').subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    if(web)assert.ok(load(name+'.png.txt').toString().includes('button "'+label+'"'));
  }
}
console.log('Vue 설치 위치 전후 24개 빌드, 앱 3개, 버튼 입력 6회와 화면 9개 확인');

const graphs=json('graphs');
assert.equal(graphs.length,6);
assert.equal(new Set(graphs.map(row=>row.snapshotId)).size,6);
for(const bundler of ['rspack','vite']){
  const builds=graphs.filter(row=>row.bundler===bundler);
  assert.deepEqual(builds.map(row=>row.layout),['before','local','linked']);
  const {payload}=builds[0];
  assert.match(payload.manifest,/^[a-f0-9]{64}$/);
  const count=bundler==='rspack'?3:2;
  assert.equal(payload.objects.length,count+1);
  assert.equal(Object.keys(payload.maps).length,count);
  for(const sha of Object.values(payload.maps))assert.match(sha,/^[a-f0-9]{64}$/);
  for(const obj of payload.objects){
    assert.match(obj.id,/^sha256:[a-f0-9]{64}$/);
    assert.ok(Number.isSafeInteger(obj.sizeBytes)&&obj.sizeBytes>0);
  }
  for(const row of builds){
    assert.match(row.apk,/^[a-f0-9]{64}$/);
    assert.deepEqual(row.payload,payload);
  }
}
console.log('Vite와 Rspack의 React 그래프 6개에서 같은 번들러의 객체와 소스맵 일치');
