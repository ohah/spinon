// 문서 전파와 실제로 교체한 문자, 조합 범위, 실행 파일과 화면을 독립적으로 비교한다.
import assert from 'node:assert/strict';
import {readFileSync,readdirSync} from 'node:fs';
import {join,relative,resolve} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {fixture} from '../composition/fixture.mjs';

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
    assert.match(device.version,web?/HeadlessChrome\/159\./:android?/^17$/:/^iOS 26\.2$/);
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

  function capture(name,platform,labels,value,focus){
    const row=json(name),image=read(name+'.png');
    const web=platform==='web',android=platform==='android';
    const device=devices.get(platform);
    assert.equal(image.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.equal(row.png,digest(image));
    const size=device.viewport.map(v=>Math.round(v*device.scale));
    assert.deepEqual([image.readUInt32BE(16),image.readUInt32BE(20)],size);
    const controls=row.tree.filter(r=>web?r.tag!=='div':r.label&&r.role!=='AXApplication');
    assert.deepEqual(controls.map(r=>r.label),labels,name);
    const field=controls[1];
    assert.equal(field.tag??field.role,web?'input':android?'android.widget.EditText':'AXTextField');
    assert.equal(field.value,value,name);
    assert.equal(field.enabled,true);
    if(android)assert.equal(field.focused,focus);
    for(const control of controls){
      const {x,y,width,height}=control.frame;
      const [w,h]=android?size:device.viewport;
      assert.ok(x>=0&&y>=0&&width>0&&height>0&&x+width<=w+1&&y+height<=h+1,name);
    }
    if(web){
      const text=read(name+'.png.txt');
      assert.equal(digest(text),row.snapshot);
      assert.ok(text.includes('textbox "Code"'));
      for(const label of labels.filter(l=>l!=='Code'))assert.ok(text.includes('StaticText "'+label+'"'));
    }else assert.equal(row.snapshot,undefined);
    screens++;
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
  return {read,build,capture,bundles,complete};
}
