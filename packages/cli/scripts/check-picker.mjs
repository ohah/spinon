import {randomBytes} from 'node:crypto';
import {once} from 'node:events';
import {createServer} from 'node:http';
import {promisify} from 'node:util';
import {execFile} from 'node:child_process';
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {copyFileSync,cpSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {mobile} from './record-host.mjs';
import {adb,simctl} from '../src/common.mjs';
import {digest} from '../src/graph-files.mjs';

const [dir,android,ios,socket,bundler='vite']=process.argv.slice(2);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
const root=resolve(dir),app=join(root,'app');
mkdirSync(root,{mode:0o700});
mkdirSync(app);
copyFileSync(new URL('../examples/native/App.css',import.meta.url),join(app,'App.css'));
copyFileSync(new URL('./picker-input.jsx',import.meta.url),join(app,'App.jsx'));
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const run=(...args)=>JSON.parse(execFileSync(process.execPath,
  [cli,...args,'--project',app,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']})).data;
const {PATH,USER,HOME,TMPDIR,IDB}=process.env;
const restricted={env:{PATH,USER,HOME,TMPDIR},timeout:30000,encoding:'utf8',stdio:'pipe'};
const sim=(action,...args)=>execFileSync('xcrun',[...simctl,action,ios,...args],restricted);
const save=(name,data)=>writeFileSync(join(root,name+'.json'),JSON.stringify(data,null,2)+'\n');

const token=randomBytes(5).toString('hex');
const files=['big','sample'].map((type,i)=>{
  const name='spinon-'+type+'-'+token+'.txt';
  const bytes=Buffer.alloc(262145-i);
  for (let n=0;n<bytes.length;n++) bytes[n]=n&255;
  const path=join(root,name);
  writeFileSync(path,bytes,{flag:'wx'});
  return {name,path,sha256:digest(bytes),size:bytes.length};
});
const mode=process.argv[7]??'all';
assert.ok(['web','android','ios','all'].includes(mode));
const config={schemaVersion:1,entry:'App.jsx',renderer:'document',platformActions:{file:true}};
writeFileSync(join(app,'spinon.json'),JSON.stringify(config));

async function browser(load) {
  const server=createServer((req,res)=>{
    if (req.url==='/app.js') res.writeHead(200,{'Content-Type':'text/javascript'}).end(load('app.js'));
    else if (req.url==='/') res.writeHead(200,{'Content-Type':'text/html; charset=utf-8'}).end(load('index.html'));
    else res.writeHead(404).end();
  });
  server.listen(0,'127.0.0.1');
  await once(server,'listening');
  const bin=process.env.AGENT_BROWSER_BIN||'agent-browser';
  const args=['--session','spinon-picker-'+token];
  const agent=(...cmd)=>execFileSync(bin,[...args,...cmd],restricted);
  const js=src=>JSON.parse(agent('eval',src));
  return {
    async start(){
      await promisify(execFile)(bin,[...args,'open','http://127.0.0.1:'+server.address().port+'/'],restricted);
      return js('({version:navigator.userAgent,locale:navigator.language,viewport:[innerWidth,innerHeight]})');
    },
    observe:()=>js("Array.from(document.querySelectorAll('#app p,button,input'),el=>({label:el.textContent,tag:el.localName,type:el.type,value:el.value}))"),
    synthetic:()=>agent('click','button'),
    cancel:()=>js("document.querySelector('input').dispatchEvent(new Event('cancel',{bubbles:true}))"),
    upload:path=>agent('upload','input[type=file]',path),
    capture:path=>agent('screenshot',path),
    close(){server.close();agent('close');},
  };
}

// 1회용 제공 앱의 Documents 폴더만 문서 선택창에 추가한다.
function provider(out,cleanup) {
  const id='dev.spinon.filefixture.r'+token;
  const bundle=join(root,'SpinonFiles.app');
  cpSync(join(out,'Spinon.app'),bundle,{recursive:true});
  const plist=join(bundle,'Info.plist');
  for (const [key,value] of Object.entries({CFBundleIdentifier:id,CFBundleName:'SpinonFiles',
      CFBundleDisplayName:'SpinonFiles',UIFileSharingEnabled:true,LSSupportsOpeningDocumentsInPlace:true})) {
    execFileSync('plutil',['-replace',key,typeof value==='string'?'-string':'-bool',String(value),plist],restricted);
  }
  execFileSync('codesign',['--force','--sign','-',bundle],restricted);
  assert.ok(!sim('listapps').includes(id));
  sim('install',bundle);
  cleanup.push(()=>sim('uninstall',id));
  const data=sim('get_app_container',id,'data').trim();
  assert.ok(data.includes('/'+ios+'/data/Containers/Data/Application/'));
  for (const {path,name} of files) copyFileSync(path,join(data,'Documents',name));
}

function downloads(cleanup) {
  const device=(...args)=>execFileSync(adb,['-s',android,...args],restricted);
  for (const {path,name,sha256} of files) {
    const dest='/sdcard/Download/'+name;
    device('shell','test','!','-e',dest);
    device('push',path,dest);
    cleanup.push(()=>device('shell','rm',dest));
    assert.equal(device('shell','sha256sum',dest).split(' ')[0],sha256);
    device('shell','am','broadcast','-a','android.intent.action.MEDIA_SCANNER_SCAN_FILE','-d','file://'+dest);
  }
}
const extract=String.raw`
import json,sys,re,xml.etree.ElementTree as ET
text=sys.stdin.read()
root=ET.fromstring(text[:text.index('</hierarchy>')+len('</hierarchy>')])
items=[]
for n in root.iter('node'):
    pkg=n.get('package')
    if pkg not in ['com.android.documentsui','com.google.android.documentsui']: continue
    label=n.get('text') or n.get('content-desc')
    if not label or n.get('enabled')!='true': continue
    left,top,right,bottom=map(int,re.findall(r'-?[0-9]+',n.get('bounds')))
    items.append(dict(package=pkg,role=n.get('resource-id'),label=label,
        frame=dict(x=left,y=top,width=right-left,height=bottom-top)))
print(json.dumps(items))
`;
function chooser(apple) {
  if (apple) {
    const rows=JSON.parse(execFileSync(IDB||'idb',['--companion',socket,'ui','describe-all'],restricted));
    return rows.filter(x=>x.AXLabel && x.enabled).map(({AXLabel:label,role,frame})=>({label,role,frame}));
  }
  const xml=execFileSync(adb,['-s',android,'exec-out','uiautomator','dump','/dev/tty'],restricted);
  return JSON.parse(execFileSync('python3',['-I','-S','-c',extract],{...restricted,input:xml}));
}

for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  if (mode!=='all' && mode!==platform) continue;
  const web=platform==='web',apple=platform==='ios',out=join(root,platform);
  const result=run('build','--bundler',bundler,'--platform',platform,'--out',out);
  const load=name=>readFileSync(join(out,name));
  for (const file of result.files) assert.equal(digest(load(file.name)),file.sha256);
  let permissions;
  if (apple) {
    const plist=JSON.parse(execFileSync('plutil',['-convert','json','-o','-',join(out,'Spinon.app/Info.plist')],restricted));
    assert.ok(!plist.UIFileSharingEnabled && !plist.LSSupportsOpeningDocumentsInPlace);
    assert.ok(!sim('listapps').includes('dev.spinon.preview.'));
    permissions=Object.keys(plist).filter(key=>key.endsWith('UsageDescription'));
  } else if (!web) {
    const manifest=execFileSync(join(process.env.ANDROID_SDK_ROOT,'build-tools/36.0.0/aapt'),
      ['dump','permissions',join(out,'Spinon.apk')],restricted);
    permissions=manifest.split('\n').filter(line=>line.startsWith('uses-permission'));
  }
  if (!web) assert.deepEqual(permissions,[]);
  const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  const cleanup=[];
  try {
    if (apple) {
      assert.match(host.device.name,/^Spinon File Check /);
      provider(out,cleanup);
    } else if (!web) downloads(cleanup);
    const device=await host.start();
    save(platform+'-build',{device,bundler,permissions,files:result.files,inputs:files.map(({path,...row})=>row)});
    async function capture(stage,message) {
      let rows;
      for(let i=0;i<14;i++) {
        await sleep(i?300:650);
        rows=host.observe('파일 선택 시험');
        if (rows.some(row=>row.label===message)) break;
      }
      const name=platform+'-'+stage;
      save(name,rows);
      host.capture(join(root,name+'.png'));
      console.log(platform,stage,rows.map(row=>row.label).join('|'));
      assert.ok(rows.some(row=>row.label===message));
      if (web) assert.equal(rows.find(row=>row.type==='file').value,'');
      return rows;
    }
    function tap(row) {
      const {x,y,width,height}=row.frame;
      assert.ok(width>0 && height>0);
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    }
    let rows=await capture('initial','대기');
    if (web) host.synthetic();
    else tap(rows.find(row=>row.label==='함수 호출' && row.enabled));
    rows=await capture('synthetic','1 unavailable');
    async function pick(file,stage) {
      if (web) return file?host.upload(file.path):host.cancel();
      tap(rows.find(row=>row.label==='파일 선택' && row.enabled));
      await sleep(apple?3200:1400);
      const items=chooser(apple);
      const name=platform+'-chooser-'+stage;
      save(name,items);
      host.capture(join(root,name+'.png'));
      if (!file && !apple) {
        assert.ok(items.length);
        return host.android('input','keyevent','4');
      }
      const target=items.filter(x=>file?(apple?x.label.startsWith(file.name.slice(0,-4)):x.label===file.name):['취소','Cancel'].includes(x.label));
      if (apple && target.length!==1) {
        // 시스템 창이 접근성 트리를 내보내지 않으면 화면을 직접 확인하고 시험 항목만 선택한다.
        console.log('ios picker',stage,file?.name??'cancel');
        for(let i=0;i<360;i++) {
          await sleep(300);
          if (host.observe('파일 선택 시험').some(x=>x.label==='파일 선택 시험')) return;
        }
        assert.fail('시뮬레이터에서 파일 선택 결과를 받지 못했습니다.');
      }
      assert.equal(target.length,1);
      tap(target[0]);
    }
    await pick(null,'cancel');
    rows=await capture('cancel','2 cancelled');
    await pick(files[0],'big');
    rows=await capture('big','3 too-large');
    await pick(files[1],'sample');
    await capture('sample','4 selected 262144');
  } finally {
    try {host.close();} finally {for(const fn of cleanup.reverse()) fn();}
  }
}
