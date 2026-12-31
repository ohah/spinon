// 문서 전파와 실제로 교체한 문자, 조합 범위, 실행 파일과 화면을 독립적으로 비교한다.
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {join,relative,resolve} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {fixture} from '../composition/fixture.mjs';

// 포커스를 전달하기 전의 검증 앱 네 개는 당시의 원본과 가공 사본을 대조한다.
// build.json 전체가 같은 경우만 허용한다. 입력 스크립트와 실행 파일은 계속 따로 확인한다.
const archived={
  android:{
    source:'2ce5174cd923af8ffd9dbe992a57a01e8b593b17a085fb6fd367b3c4b34e85b8',
    event:['008ee44d852de74081443e9e876595a5c104ec619a0b0c9be3f7855be0e733ce',
      '26aa874e6842717a18b63ccd54f6f92f0da23207579f7c1ad9be2ff44cf81046'],
    notice:['4f206427e2c9c6963a47259d27b87e13096ccf37c56a943c340cbbf1388cc9b9',
      'ea6b79c4246bb987a78426a56b3f5ea976fdb13d790a316b221f647f601012ed'],
  },
  ios:{
    source:'3c1b0d36d6b2e427ddd9791ce6afe6dddf9f8c2e89bdf58f42dc8bd9345524d2',
    event:['51e71bd65cac3dd6809d03509c40aaad8be7853b6c93399b0cabcf5a4072f8d0',
      '60394f2be55380fa9c169f6ac8d4dc0d101199cf3e0e731e232a392ebc1ad493'],
    notice:['b3b7343a63e4689b69084b6201f02f92765c666d039c48ba3d29d40537411c63',
      '22e4c162ac1f00096eb58f8d17cabf35f81d517848e37e2810ad9f20ed52d574'],
  },
};

// 화면을 여러 장 푼 뒤에도 오류를 출력하고 작업 스레드가 정리될 수 있게 한다.
// 단언 외의 예외는 그대로 전달한다.
export function checkScreens(verify){
  try{
    verify();
  }catch(error){
    if(!(error instanceof assert.AssertionError))throw error;
    console.error(error);
    process.exitCode=1;
  }
}

export function inputEvidence(sources,location,mode){
  assert.equal(process.argv.length,3);
  const root=resolve(process.argv[2]);
  const local=path=>readFileSync(new URL(path,location));
  const files=new Set(),devices=new Map(),apps=new Set(),bundles=new Map();
  function read(name){
    files.add(name);
    return readFileSync(join(root,name));
  }
  const json=path=>JSON.parse(read(path+'.json'));
  const sha=/^[0-9a-f]{64}$/;
  const payload=json('payload');
  let screens=0;
  function build(key,framework,bundler,platform){
    const entry=json(key+'/build'),{app,...device}=entry.device;
    const web=platform==='web',android=platform==='android',editor=key.includes('editor-');
    assert.deepEqual([entry.platform,entry.bundler],[platform,bundler]);
    assert.match(device.version,web?(mode==='tap'?/^Chrome\/159\./:/HeadlessChrome\/159\./):android?/^17$/:/^iOS 26\.2$/);
    if(!devices.has(platform))devices.set(platform,device);
    assert.deepEqual(device,devices.get(platform));
    if(!editor){
      assert.equal(entry.framework,framework);
      assert.deepEqual(entry.inputs,sources(framework).hashes);
    }
    assert.deepEqual(entry.files.map(f=>f.name),['app.js','app.js.map',web?'index.html':'shell.html']);
    for(const f of entry.files){
      assert.match(f.sha256,sha);
      assert.ok(f.bytes>0&&Number.isSafeInteger(f.bytes));
    }
    const group=editor?'editor':(key.startsWith('before-')?'before':web?'web-':'app-')+framework+'-'+bundler;
    if(!bundles.has(group))bundles.set(group,entry.files);
    assert.deepEqual(entry.files,bundles.get(group));
    if(web){
      assert.equal(app,undefined);
      assert.equal(entry.binary,undefined);
      return;
    }
    assert.match(app,/^dev\.spinon\.preview\.p[0-9a-f]{16}$/);
    assert.ok(!apps.has(app));
    apps.add(app);
    const pkg=payload[app];
    assert.ok(pkg);
    assert.deepEqual([pkg.platform,pkg.files,pkg.fixture,pkg.diagnostic],
      [platform,entry.files,editor,key.startsWith('diagnostic-')]);
    for(const hash of [pkg.binary,pkg.editor])assert.match(hash,sha);
    if(!android)assert.equal(pkg.binary,pkg.editor);
    if(editor){
      const native=local('../../native/'+(android?'SpinonActivity.java':'ios.mm')).toString();
      const hashes=fixture(platform,native,mode).hashes;
      const old=archived[platform];
      if(key==='editor-'+platform&&old[mode]?.[0]===digest(read(key+'/build.json'))){
        Object.assign(hashes,{source:old.source,fixture:old[mode][1]});
      }
      if(key==='duplicate-editor-android'){
        hashes.source='e9ae32db092c1f45a79af6b0de4318a08f764fbb4a13a43ec6c547d07281cb33';
        hashes.fixture='1ed19c7e48b257ee603b8973f22bc51c8c1865cef809777695ad4418090f4be4';
      }
      assert.deepEqual(entry.hashes,{...hashes,binary:pkg.editor});
      assert.deepEqual(entry.inputs,{'App.jsx':digest(local('Editor.jsx')),'App.css':digest(local('../keyboard/App.css'))});
    }else{
      assert.equal(entry.binary,pkg.binary);
      assert.equal(entry.dex,android?pkg.editor:undefined);
    }
    return pkg.editor;
  }

  function screen(name,platform){
    const row=json(name),image=read(name+'.png');
    const device=devices.get(platform);
    assert.equal(image.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.equal(row.png,digest(image));
    const size=device.viewport.map(v=>Math.round(v*device.scale));
    assert.deepEqual([image.readUInt32BE(16),image.readUInt32BE(20)],size);
    screens++;
    return row;
  }

  function capture(name,platform,labels,value,focus,extraFields=[],enabled=true){
    const row=screen(name,platform);
    const web=platform==='web',android=platform==='android';
    const device=devices.get(platform);
    const size=device.viewport.map(v=>Math.round(v*device.scale));
    const controls=row.tree.filter(r=>web?r.tag!=='div':r.label&&r.role!=='AXApplication');
    assert.deepEqual(controls.map(r=>r.label),labels,name);
    const fields=[[value,focus],...extraFields];
    for(const [index,[text,focused]] of fields.entries()){
      const field=controls[index+1];
      assert.equal(field.tag??field.role,web?'input':android?'android.widget.EditText':'AXTextField');
      assert.equal(field.value,text,name);
      assert.equal(field.enabled,index===0?enabled:true,name);
      if(android)assert.equal(field.focused,focused);
    }
    for(const control of controls){
      const {x,y,width,height}=control.frame;
      const [w,h]=android?size:device.viewport;
      assert.ok(x>=0&&y>=0&&width>0&&height>0&&x+width<=w+1&&y+height<=h+1,name);
    }
    if(web){
      const text=read(name+'.png.txt');
      assert.equal(digest(text),row.snapshot);
      for(const [i,label] of labels.entries()){
        const role=i>0&&i<=fields.length?'textbox':['eligibility','required','validity'].includes(mode)&&i===2?'button':'StaticText';
        assert.ok(text.includes(role+' "'+label+'"'));
      }
    }else assert.equal(row.snapshot,undefined);
    return row;
  }

  function complete(appCount,screenCount){
    assert.deepEqual(new Set(Object.keys(payload)),apps);
    assert.equal(apps.size,appCount);
    assert.equal(screens,screenCount);
    assert.deepEqual(new Set(readdirSync(root,{recursive:true,withFileTypes:true})
      .filter(f=>!f.isDirectory()&&!f.name.endsWith('.md')).map(f=>relative(root,join(f.parentPath,f.name)))),files);
    return screens;
  }
  return {read,build,screen,capture,bundles,complete};
}
