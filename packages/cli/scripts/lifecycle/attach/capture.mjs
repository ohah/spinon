// 저장소에서 방금 만든 시험 앱과 검사 APK에만 같은 일회용 서명을 적용한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {adb} from '../../../src/common.mjs';
import {digest} from '../../../src/graph-files.mjs';

const [folder,serial,bundler]=process.argv.slice(2);
assert.equal(process.argv.length,5);
assert.match(serial,/^emulator-[0-9]+$/);
assert.ok(['vite','rspack'].includes(bundler));
const source=file=>fileURLToPath(new URL(file,import.meta.url));
const root=resolve(folder),project=join(root,'app'),out=join(root,'out');
mkdirSync(root,{mode:0o700});
mkdirSync(project);
for(const name of ['App.jsx','spinon.json','../../../examples/native/App.css']){
  copyFileSync(source(name),join(project,name.split('/').at(-1)));
}
const run=(file,...args)=>execFileSync(file,args,{encoding:'utf8',timeout:1200000,stdio:['ignore','pipe','inherit']});
const build=JSON.parse(run(process.execPath,source('../../../src/main.mjs'),'build','--platform','android',
  '--bundler',bundler,'--project',project,'--out',out,'--json')).data;
for(const file of build.files)assert.equal(digest(readFileSync(join(out,file.name))),file.sha256);
const {id,app,dev}=JSON.parse(readFileSync(join(out,'preview.json')));
assert.match(id,/^dev\.spinon\.preview\.p[a-f0-9]{16}$/);
assert.equal(app,'Spinon.apk');
assert.equal(dev,false);
const probe=id+'.check';
const device=(...args)=>execFileSync(adb,['-s',serial,...args],{encoding:'utf8',timeout:90000}).trim();
const property=name=>device('shell','getprop',name);
assert.equal(property('ro.kernel.qemu'),'1');
const environment={api:property('ro.build.version.sdk'),os:property('ro.build.version.release'),
  abi:property('ro.product.cpu.abi')};
const sdk=process.env.ANDROID_SDK_ROOT,jar=join(sdk,'platforms/android-36/android.jar');
const bin=name=>join(sdk,'build-tools/36.0.0',name);
const raw=join(out,app);
const work=mkdtempSync(join(tmpdir(),'spinon-attach-'));
const installed=[];
const key=join(work,'local.p12');
const data=(path,file)=>execFileSync('unzip',['-p',path,file],{maxBuffer:128*1024*1024});
function payload(path,testing){
  const dex=data(path,'classes.dex');
  assert.equal(dex.includes('Ldev/spinon/attach/AttachCheck;'),testing);
  assert.equal(dex.includes('Ldev/spinon/counter/SpinonActivity;'),!testing);
  if(testing)return {dex:digest(dex)};
  return {dex:digest(dex),native:digest(data(path,'lib/arm64-v8a/libcounter.so')),
    manifest:digest(data(path,'AndroidManifest.xml'))};
}
function sign(path,name){
  const dest=join(work,name+'.apk');
  run(bin('apksigner'),'sign','--ks',key,'--ks-pass','pass:android','--out',dest,path);
  run(bin('apksigner'),'verify',dest);
  return dest;
}

try{
  const manifest=join(work,'AndroidManifest.xml');
  writeFileSync(manifest,'<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="'+probe+'">'+
    '<uses-sdk android:minSdkVersion="30" android:targetSdkVersion="36"/>'+
    '<application android:allowBackup="false"/>'+
    '<instrumentation android:name="dev.spinon.attach.AttachCheck" android:targetPackage="'+id+'"/></manifest>');
  run('javac','--release','17','-classpath',jar,'-d',work,source('AttachCheck.java'));
  run(bin('d8'),'--lib',jar,'--min-api','30','--output',work,join(work,'dev/spinon/attach/AttachCheck.class'));
  run(bin('aapt'),'package','-I',jar,'-M',manifest,'-F',join(work,'base.apk'));
  execFileSync(bin('aapt'),['add','base.apk','classes.dex'],{cwd:work});
  run(bin('zipalign'),'-f','4',join(work,'base.apk'),join(work,'aligned.apk'));
  run('keytool','-genkeypair','-keystore',key,'-alias','temporary','-keyalg','RSA','-keysize','2048',
    '-storepass','android','-validity','1','-dname','CN=SpinonTest');
  const target=sign(raw,'target'),test=sign(join(work,'aligned.apk'),'check');
  const record={version:'0.1.0-draft',environment,bundler,inputs:{},app:payload(raw,false),
    target:payload(target,false),test:payload(test,true),runs:[]};
  assert.deepEqual(record.app,record.target);
  for(const name of ['expected.json','App.jsx','spinon.json','AttachCheck.java','capture.mjs',
    '../../../examples/native/App.css','../../../native/SpinonActivity.java','../../../native/android.cc']){
    record.inputs[name]=digest(readFileSync(source(name)));
  }
  assert.equal(device('shell','pm','list','packages',id),'');
  for(const [pkg,file] of [[id,target],[probe,test]]){
    assert.match(device('install',file),/Success/);
    installed.push(pkg);
  }
  for(const path of JSON.parse(readFileSync(source('expected.json'))).paths){
    const result=device('shell','am','instrument','-w','-r','-e','path',path,probe+'/dev.spinon.attach.AttachCheck');
    assert.match(result,/INSTRUMENTATION_CODE: -1/,result);
    const pid=result.match(/^INSTRUMENTATION_RESULT: pid=(\d+)$/m)[1];
    const item=JSON.parse(result.match(/^INSTRUMENTATION_RESULT: steps=(.+)$/m)[1]);
    assert.equal(item.path,path);
    const log=device('logcat','--pid',pid,'-d','-v','raw','SpinonDocument:E','*:S');
    item.errors=log.split(/\r?\n/).filter(s=>s.includes('WGPU 표면 크기'));
    record.runs.push(item);
    writeFileSync(join(root,'run.json'),JSON.stringify(record,null,2)+'\n');
    console.log(path,item.steps.map(s=>s.name??'없음').join(' / '),item.errors.length);
  }
}finally{
  const failures=[];
  for(const pkg of installed.reverse()){
    try{assert.match(device('uninstall',pkg),/Success/);}catch(error){failures.push(error);}
  }
  rmSync(work,{recursive:true});
  if(failures.length)throw new AggregateError(failures,'시험 앱 삭제 실패');
}
