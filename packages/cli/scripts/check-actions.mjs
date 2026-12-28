import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {browser,mobile} from './record-host.mjs';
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
copyFileSync(new URL('./actions-input.jsx',import.meta.url),join(app,'App.jsx'));
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const run=(...args)=>JSON.parse(execFileSync(process.execPath,
  [cli,...args,'--project',app,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']})).data;
const {PATH,USER,HOME,TMPDIR,IDB}=process.env;
const restricted={env:{PATH,USER,HOME,TMPDIR},timeout:30000,encoding:'utf8',stdio:'pipe'};
const sim=(action,...args)=>execFileSync('xcrun',[...simctl,action,ios,...args],restricted);
const save=(name,data)=>writeFileSync(join(root,name+'.json'),JSON.stringify(data,null,2)+'\n');

const cameraReason='프로필 사진을 찍을 때 카메라를 사용합니다.';
const mode=process.argv[7]??'both';
assert.ok(['both','none','haptic'].includes(mode));
const camera=mode==='both',selection=mode!=='none';
const config={schemaVersion:1,entry:'App.jsx',renderer:'document'};
if(selection) config.platformActions={selection:true,...(camera?{cameraReason}:{})};
writeFileSync(join(app,'spinon.json'),JSON.stringify(config));
function permission(platform) {
  if (platform==='ios') {
    const rows=JSON.parse(execFileSync(IDB||'idb',['--companion',socket,'ui','describe-all'],restricted));
    const labels=rows.map(x=>x.AXLabel);
    if(!labels.includes(cameraReason)) return;
    assert.ok(labels.some(s=>s?.includes('스피논') && /카메라|camera/i.test(s)));
    const matches=rows.filter(x=>x.role==='AXButton' && x.enabled && ['허용 안 함','Don’t Allow',"Don't Allow"].includes(x.AXLabel));
    assert.equal(matches.length,1);
    return rows.filter(x=>x.AXLabel).map(({role,AXLabel:label,frame})=>({role,label,frame,deny:label===matches[0].AXLabel}));
  }
  const xml=execFileSync(adb,['-s',android,'exec-out','uiautomator','dump','/dev/tty'],restricted);
  return JSON.parse(execFileSync('python3',['-I','-S','-c',androidPrompt],{...restricted,input:xml}));
}
const androidPrompt=String.raw`
import json,sys,re,xml.etree.ElementTree as ET
text=sys.stdin.read()
root=ET.fromstring(text[:text.index('</hierarchy>')+len('</hierarchy>')])
items=[]
for n in root.iter('node'):
    pkg=n.get('package')
    if pkg not in ['com.android.permissioncontroller','com.google.android.permissioncontroller']: continue
    label=n.get('text')
    if not label: continue
    left,top,right,bottom=map(int,re.findall(r'-?[0-9]+',n.get('bounds')))
    deny=n.get('resource-id') in ['com.android.permissioncontroller:id/permission_deny_button',
        'com.google.android.permissioncontroller:id/permission_deny_button'] and n.get('enabled')=='true' and n.get('clickable')=='true'
    items.append(dict(package=pkg,role=n.get('resource-id'),label=label,enabled=n.get('enabled'),clickable=n.get('clickable'),deny=deny,
        frame=dict(x=left,y=top,width=right-left,height=bottom-top)))
print(json.dumps(items))
`;
for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  const web=platform==='web',apple=platform==='ios',out=join(root,platform);
  const result=run('build','--bundler',bundler,'--platform',platform,'--out',out);
  const load=name=>readFileSync(join(out,name));
  for(const file of result.files) assert.equal(digest(load(file.name)),file.sha256);
  let declaration;
  if (apple) {
    const plist=JSON.parse(execFileSync('plutil',['-convert','json','-o','-',join(out,'Spinon.app/Info.plist')],restricted));
    assert.equal(plist.NSCameraUsageDescription,camera?cameraReason:undefined);
    declaration=plist.NSCameraUsageDescription??null;
  } else if(!web) {
    const manifest=execFileSync(join(process.env.ANDROID_SDK_ROOT,'build-tools/36.0.0/aapt'),
      ['dump','permissions',join(out,'Spinon.apk')],restricted);
    assert.equal(manifest.includes('android.permission.CAMERA'),camera);
    assert.ok(!manifest.includes('android.permission.VIBRATE'));
    declaration=manifest.split('\n').filter(line=>line.startsWith('uses-permission'));
  }
  if (apple) assert.ok(!sim('listapps').includes('dev.spinon.preview.'));
  const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  try {
    const device=await host.start();
    save(platform+'-build',{device,bundler,mode,declaration,files:result.files});
    async function capture(stage,message) {
      let rows;
      for(let i=0;i<18;i++) {
        await sleep(i?280:500);
        rows=host.observe('기기 요청');
        if(rows.some(row=>message.test(row.label))) break;
      }
      const name=platform+'-'+stage;
      save(name,rows);
      host.capture(join(root,name+'.png'));
      console.log(platform,stage,rows.map(row=>row.label).join('|'));
      assert.ok(rows.some(row=>message.test(row.label)));
      const buttons=rows.filter(row=>row.tag==='button'||row.role?.endsWith('Button'));
      assert.equal(buttons.length,3);
      assert.ok(buttons.every(row=>row.enabled));
      return rows;
    }
    let rows=await capture('initial',/^대기$/);
    function tap(label){
      const row=rows.find(item=>item.label===label);
      assert.ok(row?.enabled);
      const {x,y,width,height}=row.frame;
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    }
    tap('함수 호출');
    rows=await capture('synthetic',/^1 camera unavailable$/);
    tap('선택 진동');
    const feedback=web||!selection?'unavailable':apple?'requested':'(?:requested|unavailable)';
    rows=await capture('feedback',new RegExp('^2 selection '+feedback+'$'));
    tap('카메라 권한');
    if (camera && !web) {
      let dialog;
      for(let n=0;n<8;n++) {
        await sleep(450);
        dialog=permission(platform);
        if (dialog?.some(x=>x.deny)) break;
      }
      if(dialog?.length) {
        assert.ok(dialog.some(x=>x.label.includes('스피논') && /사진|카메라|camera|pictures/i.test(x.label)));
        save(platform+'-prompt',dialog);
        const deny=dialog.filter(x=>x.deny);
        assert.equal(deny.length,1);
        assert.match(deny[0].label,/^(허용 안 함|허용하지 않음|Don['’]t allow|거부)$/i);
        host.capture(join(root,platform+'-prompt.png'));
        const {x,y,width,height}=deny[0].frame;
        host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
      } else assert.ok(apple);
    }
    rows=await capture('camera',web||!camera?/^3 camera unavailable$/:
      apple?/^3 camera (denied|restricted|unavailable)$/:/^3 camera denied$/);
    tap('선택 진동');
    await capture('again',new RegExp('^4 selection '+feedback+'$'));
  } finally {host.close();}
}
