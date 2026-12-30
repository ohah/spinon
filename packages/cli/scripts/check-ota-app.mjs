import assert from 'node:assert/strict';
import {wire,staging,moduleBody,stagingControl,storageCheck} from './ota-staging-control.mjs';
import {appLimit,sizeControl} from './ota-size-control.mjs';
import { execFileSync } from 'node:child_process';
import { generateKeyPairSync } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { mobile } from './record-host.mjs';
import { compile } from '../src/bundle.mjs';
import { adb, root, simctl } from '../src/common.mjs';
import { writeGraph } from '../src/graph.mjs';
import { digest } from '../src/graph-files.mjs';
import { signLocalUpdate } from '../src/ota-release.mjs';

const [dir,android,ios,socket,bundler='vite',profile='plain']=process.argv.slice(2);
assert.ok(['plain','styles','font','limit','staging','deferred','features'].includes(profile));
const font=profile==='font';
const limited=profile==='limit';
const bounded=profile==='staging';
const features=profile==='features';
const deferred=profile==='deferred'||features;
const styles=profile==='styles'||font||limited||bounded||deferred;
const fontId='spinon:///fonts/4168656d.ttf';
const face='@font-face { font-family: "Ahem"; src: url("./face.ttf") format("truetype"); }';
const sample='.sample { color: #da1066; font-family: "Ahem"; font-size: 20px; line-height: 40px; }';
const ttf=font?readFileSync(join(root,'tests/fixtures/resources/c15/Ahem.ttf')):null;
const label=key=>styles && key==='F'?'B':key;
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
const output=resolve(dir);
mkdirSync(output,{mode:0o700});
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const run=(...args)=>JSON.parse(execFileSync(process.execPath,[cli,...args,'--json'],
  {stdio:['ignore','pipe','inherit'],encoding:'utf8'})).data;
const applicationId='dev.spinon.notes',runtimeId=features?'runtime:0.1.0:feature-styles':deferred?'runtime:0.1.0:chunk-styles':'runtime:0.1.0';
const config={feature:'main',keyId:'dev',channel:'stable',dataVersion:'db-1'};
const sheet=readFileSync(join(root,'packages/cli/examples/record/App.css'),'utf8');

async function prepare(dir,platform) {
  const project=join(dir,'project');
  run('create',project,'--renderer','document');
  const feature={id:'record',entrySourceKey:'record.js'};
  if(features){
    const path=join(project,'spinon.json');
    writeFileSync(path,JSON.stringify({...JSON.parse(readFileSync(path)),featureEntries:[feature]}));
  }
  const {privateKey,publicKey}=generateKeyPairSync('ed25519');
  const architecture=platform==='android'?'arm64-v8a':'arm64';
  const policy=join(dir,'policy.json');
  writeFileSync(policy,JSON.stringify({...config,applicationId,runtimeId,platform,architecture,
    publicKey:[...Buffer.from(publicKey.export({format:'jwk'}).x,'base64url')]}));
  if(font)writeFileSync(join(project,'face.ttf'),ttf);
  const ids={},packets={},graphs={};
  let size,control;
  for (const [index,key] of [...'ABCDEF'].entries()) {
    const out=join(dir,key);
    const padding=key==='A'?28:key==='F'?36:44;
    if (styles) {
      writeFileSync(join(project,'App.css'),deferred?sheet.replace('padding: 28px','padding: 16px'):
        '@import "./theme.css";\n'+sheet.replace('.page { padding: 28px; }',''));
      writeFileSync(join(project,'theme.css'),'@import "./spacing.css";\n.title { color: #162b49; }'+
        (font?'\n'+face+'\n'+sample:''));
      writeFileSync(join(project,'spacing.css'),'.page { padding: '+padding+'px; }');
    } else writeFileSync(join(project,'App.css'),sheet.replace('padding: 28px','padding: '+padding+'px'));
    const records=deferred?"import './theme.css';":bounded&&label(key)==='B'?moduleBody():'';
    writeFileSync(join(project,'record.js'),records+"globalThis.loads=(globalThis.loads||0)+1;export const name='"+label(key)+"+';");
    const failure=key==='C'?"if (!globalThis.loads) throw Error('failed candidate')":
      key==='D'?'if (!globalThis.loads) { for(;;){} }':'';
    writeFileSync(join(project,'App.jsx'),`import {useState} from 'react'
${failure}
export default function App(){
  const [label,setLabel]=useState('')
  async function load(){
    const first=await import('./record.js')
    const second=await import('./record.js')
    setLabel(first===second && globalThis.loads===1?first.name:'중복')
  }
  return <div className="page">
    <p className="title">출석 기록</p>
    {label?<p id="spinon-ota-ready">{label}</p>:<p>${label(key)}</p>}
    ${font?'<p className="sample">{label?"XXXXXX":"XXXX"}</p>':''}<button onClick={load}>열기</button>
  </div>
}`);
    const build=key==='A' ? run('graph','--embed','--ota-preview',policy,
      ...(limited?['--max-wire-bytes',String(appLimit)]:[]),
      ...(bounded?['--max-wire-bytes',String(wire),'--max-staging-bytes',String(staging)]:[]),
      '--app-id',applicationId,
      '--runtime-id',runtimeId,'--project',project,'--out',out,'--platform',platform,'--bundler',bundler) :
      await writeGraph(await compile(project,platform,'production',bundler,true,'document'),out,
        applicationId,runtimeId,undefined,performance.now());
    ids[key]=build.snapshotId;
    graphs[key]={snapshotId:build.snapshotId,chunks:build.chunks,manifest:digest(readFileSync(join(out,'manifest.json')))};
    if (styles) {
      const graph=JSON.parse(readFileSync(join(out,'manifest.json')));
      graphs[key].objects=Object.fromEntries(graph.resources.map(r=>[r.id,r.objectId]));
      if(font){
        assert.equal(graphs[key].objects[fontId],'sha256:'+digest(ttf));
        assert.deepEqual(graph.resources.find(r=>r.id==='theme.css').references,[
          {kind:'stylesheet-import',resourceId:'spacing.css'},{kind:'asset-url',resourceId:fontId},
        ]);
        writeFileSync(join(dir,key+'-manifest.json'),readFileSync(join(out,'manifest.json')),{flag:'wx'});
      }
      const refs=graph.resources.filter(r=>r.kind==='stylesheet').map(r=>[r.id,(r.references??[]).map(c=>c.resourceId)]);
      assert.deepEqual(refs,[['app.css',deferred?[]:['theme.css']],['theme.css',font?['spacing.css',fontId]:['spacing.css']],['spacing.css',[]]]);
      if (deferred) {
        const entry=graph.chunks.find(c=>c.id==='app.js');
        assert.equal(entry.kind,'entry');
        const [owner]=graph.chunks.filter(c=>c.resourceIds.includes('theme.css'));
        assert.deepEqual(entry.resourceIds,['app.css']);
        assert.ok(entry.dependencies.some(d=>d.kind==='dynamic' && d.chunkId===owner.id));
        if(features){
          assert.equal(owner.kind,'entry');
          assert.deepEqual(graph.features,[{id:'main',entryChunkId:entry.id},{id:feature.id,entryChunkId:owner.id}]);
          assert.deepEqual(build.featureEntries,[{...feature,entryChunkId:owner.id}]);
          assert.deepEqual(build.featureDependencies[1].resourceIds,[owner.id,'theme.css','spacing.css'].sort());
        }
        graphs[key].owner=owner.id;
        writeFileSync(join(dir,key+'-manifest.json'),readFileSync(join(out,'manifest.json')),{flag:'wx'});
      }
    }
    if (!failure) assert.ok(build.chunks>=2);
    if (key==='A') continue;
    const base=join(dir,key==='B'?'A':'B');
    await signLocalUpdate({directory:out,base,privateKey,...config,sequence:index*2-1,
      rollbackExpiresAt:Math.floor(Date.now()/1000)+3600});
    const file=join(dir,key+'.spu');
    const report=run('pack-local','--config',policy,'--base',base,'--graph',out,'--out',file);
    packets[key]=readFileSync(file);
    assert.equal(report.wireBytes,packets[key].length);
    graphs[key].wireBytes=report.wireBytes;
    if(bounded){
      assert.ok(report.wireBytes<=wire);
      if(key==='B')control=stagingControl(dir,packets.B,report);
    }
    if(limited){
      assert.ok(report.wireBytes<=appLimit);
      if(key==='B'){
        const control=sizeControl(dir,packets.B,report);
        packets.large=control.large;
        size=control.report;
      }
    }
    if (styles && key==='F') {
      const {objects}=graphs.F;
      const changed=Object.keys(objects).filter(id=>objects[id]!==graphs.B.objects[id]);
      assert.deepEqual(Object.keys(objects),Object.keys(graphs.B.objects));
      assert.deepEqual(changed,['spacing.css']);
      assert.equal(report.fetchedObjects,1);
      assert.equal(report.reusedObjects,new Set(Object.values(objects)).size-1);
      graphs.F.transfer={changed,reused:report.reusedObjects,fetched:report.fetchedObjects};
    }
  }
  packets.forged=Buffer.from(packets.C);
  packets.forged[8+packets.forged.readUInt32BE(4)]^=1;
  return {ids,packets,graphs,size,control};
}

for (const [platform,id] of [['android',android],['ios',ios]]) {
  const path=join(output,platform);
  mkdirSync(path);
  const {ids,packets,graphs,size,control}=await prepare(path,platform);
  const out=join(path,'A');
  const host=mobile(platform,out,JSON.parse(readFileSync(join(out,'preview.json'))),id,socket);
  try {
    const device=await host.start();
    const app=device.app;
    assert.match(app,/^dev\.spinon\.preview\.p[0-9a-f]{16}$/);
    const apple=platform==='ios';
    const sim=(...args)=>execFileSync('xcrun',[...simctl,...args],{encoding:'utf8'}).trim();
    const directory=apple?join(sim('get_app_container',id,app,'data'),'Library/Application Support'):'files';
    const stateFile='spinon-ota/state.json';
    const state=()=>apple?readFileSync(join(directory,stateFile),'utf8'):
      host.android('run-as',app,'cat','files/'+stateFile);
    const observations=[];
    const save=()=>writeFileSync(join(path,'result.json'),JSON.stringify({bundler,platform,device,graphs,observations,size,storage:control?.proof},null,2)+'\n');
    const scale=apple?1:device.scale;
    function put(name,data) {
      if (apple) {
        writeFileSync(join(directory,'update.tmp'),data,{flag:'wx'});
        renameSync(join(directory,'update.tmp'),join(directory,name));
      } else {
        execFileSync(adb,['-s',id,'shell','-T',"run-as "+app+" sh -c 'cat > files/update.tmp && mv files/update.tmp files/"+name+"'"],{input:data});
      }
    }
    async function stage(step,key,highWater,reasons,trial=false,confirm=true) {
      const ready=async(tapped)=>{
        const expected=tapped?label(key)+'+':label(key);
        const name=step+(tapped?'-tap':'');
        let rows,button;
        for (let i=0;i<36;i++) {
          await sleep(250);
          rows=host.observe();
          button=rows.find(row=>row.label==='열기' && row.role.endsWith('Button'));
          if (button?.enabled && rows.some(row=>row.label===expected)) break;
        }
        const image=join(path,name+'.png');
        host.capture(image);
        const raw=state();
        const record=step==='corrupt'?null:JSON.parse(raw).state;
        observations.push({name,expected,rows,png:digest(readFileSync(image)),state:record && {
          highWater:record.highWater,trial:record.trial,starting:record.starting,attempt:record.attempt,reports:record.reports}});
        save();
        assert.ok(button?.enabled && rows.some(row=>row.label===expected),platform+' '+name+' '+expected);
        if (font)assert.ok(rows.some(item=>item.label===(tapped?'XXXXXX':'XXXX')));
        const x=button.frame.x;
        assert.ok(Math.abs(x/scale-(deferred&&!tapped?16:key==='A'?28:key==='F'?36:44))<=1);
        if (record) {
          assert.equal(record.highWater,highWater);
          assert.equal(record.trial,trial&&!tapped);
          assert.equal(record.starting,key!=='A'&&!tapped);
          assert.deepEqual(record.reports.map(r=>[r.snapshotId,r.reason,r.fallback,r.highWater]),
            reasons.map((reason,i)=>[ids['CDE'[i]],reason,ids.B,4+i*2]));
          assert.ok(record.reports.every((r,i)=>r.attempt<record.attempt && (!i || record.reports[i-1].attempt<r.attempt)));
        } else assert.equal(raw,'invalid');
        console.log(platform,name,expected,x,record?.highWater,record?.starting);
        return button.frame;
      };
      const {x,y,width,height}=await ready(false);
      if (!confirm) return;
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
      await ready(true);
    }
    const storage=bounded?storageCheck({control,apple,directory,app,id,put,packet:packets.B}):null;
    function restart(packet,step) {
      if (apple) sim('terminate',id,app);
      else host.android('am','force-stop',app);
      if (step) storage.prepare(step);
      else if (packet==='corrupt') put(stateFile,Buffer.from('invalid'));
      else if (packet) put('spinon-update.spu',packets[packet]);
      if (apple) sim('launch',id,app);
      else host.android('am','start','-W','-n',app+'/dev.spinon.counter.SpinonActivity');
    }
    await stage('builtin','A',0,[]);
    if(limited){
      restart('large');
      await stage('over','A',0,[]);
      const file='spinon-update.spu';
      const remains=apple?existsSync(join(directory,file)):
        host.android('run-as',app,'ls','-1','files').split(/\s+/).includes(file);
      assert.equal(remains,false);
      size.removed=true;
      save();
    }
    if(storage){
      for(const step of ['empty','damaged']){
        restart('B',step);
        await stage(step,'A',0,[]);
        storage.finish();
        save();
      }
    }
    restart('B',storage?'signed':undefined);
    await stage('signed','B',1,[],true);
    if(storage){
      storage.finish();
      save();
    }
    restart();
    await stage('restart','B',1,[]);
    restart('forged');
    await stage('forged','B',1,[]);
    restart('B');
    await stage('replay','B',1,[]);
    const errors=['javascript','timeout','interrupted'];
    restart('C');
    await stage('throw','B',4,errors.slice(0,1));
    restart('D');
    await stage('timeout','B',6,errors.slice(0,2));
    restart('E');
    await stage('pending','E',7,errors.slice(0,2),true,false);
    restart();
    await stage('recover','B',8,errors);
    restart('F');
    await stage('next','F',9,errors,true);
    restart('corrupt');
    await stage('corrupt','A',0,[]);
    assert.equal(observations.length,bounded?25:limited?23:21);
  } finally { host.close(); }
}
