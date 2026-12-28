// 수집한 앱 결과를 재실행 없이 다시 검사한다. 플랫폼마다 새 프로세스에서 원본을 빌드한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdtempSync,readFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {createProject} from './integrated-project.mjs';
import {inspectDependencies,digest} from './framework-dependencies.mjs';

const [path,filter,selected,system]=process.argv.slice(2);
const self=fileURLToPath(import.meta.url);
const read=path=>JSON.parse(readFileSync(path,'utf8'));
assert.ok(path);
const root=resolve(path);
const frameworks=['react','vue','svelte'],bundlers=['vite','rspack'],platforms=['web','android','ios'];
if(system){
  assert.ok(frameworks.includes(filter)&&bundlers.includes(selected)&&platforms.includes(system));
  const {framework,bundler,files,config}=read(join(root,system+'-build.json'));
  assert.equal(framework,filter);
  assert.equal(bundler,selected);
  assert.match(config.networkOrigin,/^http:\/\/127\.0\.0\.1:[1-9]\d{0,4}$/);
  assert.ok(new URL(config.networkOrigin).port);
  assert.match(config.storageId,/^sync_[0-9a-f]{12}$/);
  const temp=mkdtempSync(join(tmpdir(),'spinon-host-'));
  const dir=join(temp,'app');
  try {
    assert.deepEqual(createProject(dir,framework,config.networkOrigin,config.storageId),config);
    const build=framework==='react'?
      await (await import('../src/bundle.mjs')).compile(dir,system,'production',bundler,false,'document'):
      await (await import('../src/frameworks.mjs')).compileFramework(dir,system,'production',framework,bundler);
    if(system==='web') (await import('../src/settings.mjs')).addSettings(build,config.storageId);
    const {report}=build;
    assert.equal(report.bundler,bundler);
    assert.equal(report.platform,system);
    assert.equal(report.framework,framework==='react'?undefined:framework);
    assert.deepEqual(report.files,files);
    assert.equal(files.length,3);
    const map=JSON.parse(build.map);
    inspectDependencies(framework,report,map);
    for(const [name,file] of [[config.entry,join(dir,config.entry)],
        ['spinon/platform.mjs',new URL('../../platform/src/index.mjs',import.meta.url)]]) {
      assert.ok(report.modules.includes(name));
      const index=map.sources.indexOf(name);
      assert.notEqual(index,-1,name);
      assert.equal(digest(map.sourcesContent[index]),digest(readFileSync(file)));
    }
  } finally {rmSync(temp,{recursive:true,force:true});}
} else {
  assert.ok(!filter&&!selected || frameworks.includes(filter)&&bundlers.includes(selected));
  let count=0;
  const ids=new Set(),apps=new Set();
  for(const framework of frameworks) for(const bundler of bundlers) {
    if(filter && (filter!==framework || selected!==bundler)) continue;
    const dir=filter?root:join(root,bundler,framework);
    for(const platform of platforms) {
      const load=name=>read(join(dir,platform+'-'+name+'.json'));
      const {device,config}=load('build');
      assert.ok(!ids.has(config.storageId));
      ids.add(config.storageId);
      if(platform!=='web'){
        assert.match(device.app,/^dev\.spinon\.preview\.p[0-9a-f]{16}$/);
        assert.ok(!apps.has(device.app));
        apps.add(device.app);
      }
      execFileSync(process.execPath,[self,dir,framework,bundler,platform],{stdio:'inherit'});
      let requests;
      for(const [stage,message,enabled] of [['initial','대기',true],['saved','저장 완료 17',false],
          ['resumed','복원 완료 20',true],['cleared','삭제 완료 23',false]]){
        const {rows,wire,aborted}=load(stage);
        const labels=rows.filter(x=>x.label).map(x=>x.label);
        assert.deepEqual(labels,[...(platform==='ios'?['스피논']:[]),'기록 동기화',message,'실행']);
        const button=rows.find(x=>x.label==='실행');
        assert.equal(button.enabled,enabled);
        assert.equal(button.tag||button.role,platform==='web'?'button':platform==='ios'?'AXButton':'android.widget.Button');
        const png=readFileSync(join(dir,platform+'-'+stage+'.png'));
        assert.equal(png.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
        if(stage==='initial'){
          assert.equal(aborted,false);
          assert.deepEqual(wire,[]);
        } else {
          if (stage==='saved'){
            const seen=wire.filter(x=>x.path==='/seen');
            assert.ok(seen.length>=1 && seen.length<=10 && seen.every(x=>x.method==='GET'&&!x.body));
            assert.deepEqual(wire.filter(x=>x.path!=='/seen'),[
              {method:'GET',path:'/hold',body:''},
              {method:'GET',path:'/retry',body:''},
              {method:'POST',path:'/note?q=%EC%84%9C%EC%9A%B8+73',body:'0001497fff'},
            ]);
            requests=wire;
          } else assert.equal(aborted,true);
          assert.deepEqual(wire,requests);
        }
      }
      count++;
    }
  }
  assert.equal(count,filter?3:18);
  console.log('X10 빌드 '+count+'개, 파일 '+count*3+'개, 화면 '+count*4+'단계 대조');
}
