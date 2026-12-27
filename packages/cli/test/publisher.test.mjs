import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { generateKeyPairSync } from 'node:crypto';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { signLocalUpdate } from '../src/ota-release.mjs';

const cli = fileURLToPath(new URL('../src/main.mjs',import.meta.url));
function invoke(status, ...args) {
  const result = spawnSync(process.execPath,[cli,...args,'--json'],{encoding:'utf8',timeout:200000});
  assert.equal(result.status,status,result.stderr || result.stdout);
  const packet = JSON.parse(result.stdout);
  assert.equal(packet.ok,status === 0);
  return packet.data ?? packet.error;
}

test('개발용 발행 명령은 서명된 기준과 목적 경로를 생략할 수 없다',()=>{
  for (const args of [['publish-local','--graph','candidate'],['pull-local','--base','base'],
    ['pull-local','--store','one','--store','two'],['publish-local','--out','out']]) {
    assert.equal(invoke(2,...args).code,'USAGE');
  }
});

for (const bundler of ['vite','rspack']) {
  for (const platform of ['android','ios']) {
    test(bundler+' '+platform+' 그래프의 발행, 재발행 거절과 수신 원본 검증',async t=>{
      const root = mkdtempSync(join(tmpdir(),'spinon-publish-'));
      t.after(()=>rmSync(root,{recursive:true,force:true}));
      const app = join(root,'앱');
      const config = join(root,'검증 설정.json');
      const store = join(root,'registry');
      const base = join(root,'base'), directory = join(root,'next'), out = join(root,'pulled');
      const applicationId = 'net.example.demo', runtimeId = 'dev.1';
      const {privateKey,publicKey} = generateKeyPairSync('ed25519');
      const scope = {channel:'stable',keyId:'dev',dataVersion:'db-1'};
      invoke(0,'create',app);
      writeFileSync(join(app,'App.jsx'),"export default () => <button onClick={()=>import('./detail.js')}>메뉴</button>;");
      const build = (dir,n)=>{
        writeFileSync(join(app,'detail.js'),'export const item = '+n+';');
        return invoke(0,'graph','--project',app,'--platform',platform,'--app-id',applicationId,
          '--runtime-id',runtimeId,'--bundler',bundler,'--out',dir);
      };
      const first = build(base,1), next = build(directory,2);
      assert.ok(next.chunks >= 2);
      writeFileSync(config,JSON.stringify({...scope,applicationId,runtimeId,...next.target,
        feature:'main',publicKey:[...Buffer.from(publicKey.export({format:'jwk'}).x,'base64url')]}));
      await signLocalUpdate({base,directory,privateKey,...scope,sequence:1,
        rollbackExpiresAt:Math.floor(Date.now()/1000)+3600});
      const args = ['--config',config,'--store',store,'--base',base];
      const publish = ['publish-local',...args,'--graph',directory];
      const saved = invoke(0,...publish);
      assert.equal(saved.baseSnapshotId,first.snapshotId);
      assert.equal(saved.snapshotId,next.snapshotId);
      assert.equal(saved.writtenObjects + saved.reusedObjects,next.objects);
      assert.equal(saved.affectedScope,'app');
      assert.equal(invoke(8,...publish).details.reason,'Stale');
      const pulled = invoke(0,'pull-local',...args,'--out',out);
      const old = JSON.parse(readFileSync(join(base,'manifest.json')));
      const known = new Set(old.objects.map(obj => obj.id));
      const manifest = JSON.parse(readFileSync(join(directory,'manifest.json')));
      const reused = manifest.objects.filter(obj => known.has(obj.id)).length;
      assert.deepEqual(pulled,{updated:true,snapshotId:next.snapshotId,
        reusedObjects:reused,fetchedObjects:manifest.objects.length - reused});
      assert.equal(saved.reusedObjects,reused);
      for (const path of ['manifest.json','release.json','release.sig',
        ...manifest.objects.map(obj => join('objects',obj.id.slice(7)))]) {
        assert.deepEqual(readFileSync(join(out,path)),readFileSync(join(directory,path)));
      }
      assert.equal(existsSync(join(out,'maps')),false);
      assert.equal(invoke(3,'pull-local',...args,'--out',out).code,'PROJECT');
      const empty = join(root,'already-current');
      assert.deepEqual(invoke(0,'pull-local','--config',config,'--store',store,'--base',out,'--out',empty),
        {updated:false,snapshotId:null});
      assert.equal(existsSync(empty),false);
      t.diagnostic(JSON.stringify({platform,bundler,chunks:next.chunks,...saved,fetchedObjects:pulled.fetchedObjects}));
    });
  }
}
