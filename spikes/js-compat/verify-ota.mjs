import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { generateKeyPairSync,randomUUID } from 'node:crypto';
import { cp, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import { promisify } from 'node:util';
import { storeCheck } from './ota-store.mjs';
import { cycleObjects,sample,verification } from './module-cycle.mjs';
import { signLocalUpdate } from '../../packages/cli/src/ota-release.mjs';
import { digest,writeLocalGraph } from '../../packages/cli/src/graph-files.mjs';

const [bin,devices,simulator,emulator]=process.argv.slice(2);
const streamed=process.argv[6]==='--stream';
assert.ok(process.argv.length===6 || (process.argv.length===7 && streamed));
const command=streamed ? '--ota-stream' : '--ota';
const bundles=new Map(), requests=[];
assert.ok(bin && devices && simulator && /^emulator-[0-9]+$/.test(emulator));
const run=async(cmd,...args)=>{
  try {
    const {stdout}=await promisify(execFile)(cmd,args,{timeout:30000});
    return stdout.trim();
  } catch(error) {
    console.error(error.stdout,error.stderr);
    throw error;
  }
};
const adb=(...args)=>run('adb','-s',emulator,...args);

async function prepare(root,platform,architecture,tool) {
  const cli=fileURLToPath(new URL('../../packages/cli/src/main.mjs',import.meta.url));
  const project=join(root,'react');
  await run(process.execPath,cli,'create',project);
  await writeFile(join(project,'App.jsx'),`import {useState} from 'react';
globalThis.bootCount=(globalThis.bootCount||0)+1;
export default function App(){
  const [text,setText]=useState('B');
  return <button onClick={async ()=>{const m=await import('./step.js');setText(m.value)}}>{text}</button>;
}`);
  await writeFile(join(project,'step.js'),"export const value='B+';");
  const {data:built}=JSON.parse(await run(process.execPath,cli,'graph','--platform',platform,
    '--project',project,'--out',join(root,'B'),'--bundler',tool,'--app-id','net.example.app',
    '--runtime-id','runtime:test','--json'));
  assert.ok(built.chunks>=2);
  console.log('react='+JSON.stringify({tool,platform,id:built.snapshotId,chunks:built.chunks}));
  await rm(project,{recursive:true});
  const {privateKey,publicKey}=generateKeyPairSync('ed25519');
  const key=Buffer.from(publicKey.export({format:'jwk'}).x,'base64url');
  await writeFile(join(root,'key.hex'),key.toString('hex'));
  const config=join(root,'config.json');
  if (streamed) await writeFile(config,JSON.stringify({
    applicationId:'net.example.app',platform,architecture,runtimeId:'runtime:test',feature:'main',
    keyId:'dev',channel:'stable',dataVersion:'db-1',publicKey:[...key],
  }));
  const versions=['A','B','C','D','E','F'];
  for(const [i,id] of versions.entries()){
    const directory=join(root,id);
    const data=Buffer.from(`
      globalThis.bootCount=(globalThis.bootCount||0)+1;
      const button=document.createElement('button');
      button.appendChild(document.createTextNode('${id}'));
      document.appendChild(button);
      ${id==='C' ? "throw Error('broken candidate');" : id==='D' ? 'for(;;){}' : ''}
    `);
    const objectId='sha256:'+digest(data);
    const manifest={graphSchemaVersion:1,applicationId:'net.example.app',target:{platform,architecture},
      runtimeId:'runtime:test',snapshotId:id,features:[{id:'main',entryChunkId:'main'}],
      chunks:[{id:'main',kind:'entry',moduleFormat:'esm',javascriptResourceId:'app.js',dependencies:[],resourceIds:[]}],
      resources:[{id:'app.js',kind:'javascript',mediaType:'text/javascript',objectId}],
      objects:[{id:objectId,sizeBytes:data.length}]};
    if (id==='F') {
      await sample(root,{applicationId:manifest.applicationId,platform,architecture,runtimeId:manifest.runtimeId},id,data.toString());
      // 검사 스크립트는 서명된 모듈과 분리해 일반 스크립트의 출처 제한도 확인한다.
      await writeFile(join(root,'verify.js'),verification([true,'한글',true,42,'shared,main,lazy']));
      const signed=JSON.parse(await readFile(join(directory,'manifest.json'),'utf8'));
      assert.equal(signed.chunks.length,6);
      const {['boot.js']:boot,...objects}=Object.fromEntries(signed.resources.map(r=>[r.id,r.objectId]));
      assert.deepEqual(objects,cycleObjects);
      assert.match(boot,/^sha256:[a-f0-9]{64}$/);
      console.log('cycle='+JSON.stringify(objects));
    } else if (id!=='B') await writeLocalGraph(directory,{manifest,files:new Map([[objectId,data]])});
    if (id==='A') continue;
    const base=join(root,id==='B'||id==='F'?'A':'B');
    await signLocalUpdate({directory,base,privateKey,keyId:'dev',channel:'stable',dataVersion:'db-1',
      sequence:i*2-1,rollbackExpiresAt:Math.floor(Date.now()/1000)+3600});
    if (streamed) {
      const file=join(root,id+'.spu');
      const {data}=JSON.parse(await run(process.execPath,cli,'pack-local','--config',config,'--base',base,
        '--graph',directory,'--out',file,'--json'));
      const bytes=await readFile(file);
      assert.equal(data.wireBytes,bytes.length);
      bundles.set(id,bytes);
      await rm(file);
    }
  }
  const checkStore=await storeCheck(root);
  if (streamed) {
    const forged=Buffer.from(bundles.get('B'));
    forged[8+forged.readUInt32BE(4)]^=1;
    bundles.set('forged',forged);
    bundles.set('cut',forged.subarray(0,32));
    for (const id of versions.slice(1)) await rm(join(root,id),{recursive:true});
    await rm(config);
    return {good:built.snapshotId,checkStore};
  }
  await cp(join(root,'B'),join(root,'forged'),{recursive:true});
  await writeFile(join(root,'forged','release.sig'),Buffer.alloc(64));
  return {good:built.snapshotId,checkStore};
}

const root=await mkdtemp(join(tmpdir(),'spinon-ota-'));
const remote='/data/local/tmp/spinon-ota-'+randomUUID();
const events=[];
const server=createServer(async(req,res)=>{
  if(streamed && req.method==='GET' && req.url.startsWith('/bundle/')) {
    const id=req.url.slice('/bundle/'.length);
    const data=bundles.get(id);
    if(!data) return res.writeHead(404).end();
    requests.push(id);
    res.writeHead(200,{'Content-Length':id==='cut'?64:data.length,Connection:'close'});
    return res.end(data);
  }
  if(req.url!=='/failures' || req.method!=='POST') return res.writeHead(404).end();
  const parts=[];
  for await(const part of req) parts.push(part);
  events.push(JSON.parse(Buffer.concat(parts)));
  res.writeHead(events.length===1?503:204).end();
});
let created=false,reverse;
try {
  await new Promise((resolve,reject)=>server.once('error',reject).listen(0,'127.0.0.1',resolve));
  const port=String(server.address().port);
  for (const tool of ['vite','rspack']) for (const [platform,architecture] of [['ios','arm64'],['android','arm64-v8a']]) {
    events.length=0;
    requests.length=0;
    bundles.clear();
    const local=await mkdtemp(join(root,platform));
    const {good,checkStore}=await prepare(local,platform,architecture,tool);
    const android=platform==='android';
    if (android && !created) {
      await adb('shell','mkdir',remote);
      created=true;
      await adb('push',join(bin,'android-session'),remote+'/runner');
      await adb('shell','chmod','700',remote+'/runner');

      reverse=await adb('reverse','tcp:0','tcp:'+port);
      assert.match(reverse,/^[0-9]+$/);
    }
    const deviceData=remote+'/'+tool;
    if (android) await adb('push',local,deviceData);
    const file='/persist/state.json';
    let saved;
    for (const stage of ['prepare','restart','report-state','online']){
      if (!streamed && stage==='restart') {
        for (const id of ['B','C','D','E','forged']) {
          if (android) await adb('shell','rm','-r',deviceData+'/'+id);
          else await rm(join(local,id),{recursive:true});
        }
      }
      if (!streamed && stage==='online') {
        if (android) await adb('shell','rm','-r',deviceData+'/F');
        else await rm(join(local,'F'),{recursive:true});
      }
      const output=android
        ? await adb('shell',remote+'/runner',command,deviceData,stage,reverse)
        : await run('xcrun','simctl','--set',devices,'spawn',simulator,join(bin,'ios-session'),command,local,stage,port);
      console.log(output);
      const store=android ? join(local,'check-'+stage) : join(local,'persist');
      if (android) await adb('pull',deviceData+'/persist',store);
      console.log('stored='+JSON.stringify(await checkStore(store,stage,output)));
      if(stage==='prepare') {
        assert.match(output,/quota=refused retry=ok/);
        assert.equal(output.match(/reclaimed graphs=1 /g)?.length,2);
      }
      if(stage==='restart') assert.match(output,/reclaimed graphs=2 /);
      if (stage==='report-state') {
        assert.ok(output.includes('report-state platform='+platform+' flush=-5 calls=1 preserved=1'));
      }
      if (stage!=='prepare') {
        assert.match(output,/signed-cycle=ok meta=ok cache=ok errors=ok origin=ok/);
        // 콜백의 반환값과 독립적으로 각 프로세스가 종료된 뒤 남긴 레코드를 직접 읽는다.
        const raw=android ? await adb('shell','cat',deviceData+file) : await readFile(local+file,'utf8');
        const {state}=JSON.parse(raw);
        const {snapshotId,sequence}=JSON.parse(state.active.body);
        const {attempt,highWater,reports}=state;
        assert.deepEqual([snapshotId,sequence,highWater,state.starting,state.trial],['F',9,9,false,false]);
        assert.equal(attempt,{restart:10,'report-state':11,online:12}[stage]);
        assert.deepEqual(reports.map(r=>r.attempt),stage==='online'?[]:[3,5,7,8]);
        if(stage==='restart')saved=state;
        else assert.deepEqual(state,{...saved,attempt,reports:stage==='online'?[]:saved.reports});
        console.log('record='+JSON.stringify({stage,snapshotId,attempt,highWater,pending:reports.map(r=>r.attempt)}));
      }
      if (stage!=='online') assert.equal(events.length,0);
      if (stage==='prepare'||stage==='restart') assert.match(output,/react=B->B[+] lazy=ok/);
    }
    assert.deepEqual(events[0],events[1]);
    assert.deepEqual(events.slice(1).map(r=>[r.snapshotId,r.reason,r.fallback,r.highWater]),[
      ['C','javascript',good,4],['D','timeout',good,6],['E','interrupted',good,8],[good,'unhealthy','A',8],
    ]);
    console.log('ack='+JSON.stringify(events.slice(1)));
    const broken='broken';
    if (android) await adb('shell','printf '+broken+' > '+deviceData+file);
    else await writeFile(local+file,broken);
    const damaged=android ?
      await adb('shell',remote+'/runner',command,deviceData,'damaged',reverse) :
      await run('xcrun','simctl','--set',devices,'spawn',simulator,join(bin,'ios-session'),command,local,'damaged',port);
    assert.match(damaged,/damaged=protected builtin-only=ok/);
    assert.equal(android ? await adb('shell','cat',deviceData+file) : await readFile(local+file,'utf8'),broken);
    console.log(damaged);
    if (streamed) {
      assert.deepEqual(requests,['cut','forged','B','B','C','C','D','E','F','F']);
      console.log('requests='+JSON.stringify(requests));
    }
  }
} finally {
  server.close();
  if(reverse && /^[0-9]+$/.test(reverse)) await adb('reverse','--remove','tcp:'+reverse);
  if(created) await adb('shell','rm','-r',remote);
  await rm(root,{recursive:true,force:true});
}
