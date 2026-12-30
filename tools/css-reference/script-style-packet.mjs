import assert from 'node:assert/strict';
import {execFileSync,spawnSync} from 'node:child_process';
import {generateKeyPairSync} from 'node:crypto';
import {statSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {writeLocalGraph} from '../../packages/cli/src/graph-files.mjs';
import {signLocalUpdate} from '../../packages/cli/src/ota-release.mjs';

const cli=fileURLToPath(new URL('../../packages/cli/src/main.mjs',import.meta.url));

// 두 화면의 실제 그래프를 사용한다. 테스트 키는 프로세스 안에서만 보관한다.
export async function measurePacket(dir,key,before,after,changedId='component.css') {
  const base=join(dir,key+'-base'),directory=join(dir,key+'-candidate');
  const policy=join(dir,key+'.json'),packet=join(dir,key+'.spu');
  const {applicationId,runtimeId,target}=after.manifest;
  const config={feature:'main',keyId:'dev',channel:'stable',dataVersion:'db-1'};
  const {privateKey,publicKey}=generateKeyPairSync('ed25519');
  writeFileSync(policy,JSON.stringify({...config,applicationId,runtimeId,...target,
    publicKey:[...Buffer.from(publicKey.export({format:'jwk'}).x,'base64url')]}));
  await writeLocalGraph(base,before);
  await writeLocalGraph(directory,after);
  await signLocalUpdate({directory,base,privateKey,...config,sequence:1,
    rollbackExpiresAt:Math.floor(Date.now()/1000)+3600});
  const args=[cli,'pack-local','--config',policy,'--base',base,'--graph',directory,'--json'];
  const run=(...flags)=>JSON.parse(execFileSync(process.execPath,[...args,...flags],{encoding:'utf8'})).data;
  const {wireBytes,sizes}=run('--dry-run');
  // 한 객체의 원본은 압축 뒤 본문과 압축으로 줄어든 바이트를 합친 값이다.
  assert.equal(sizes.payloadBytes+sizes.gzipSavingsBytes,after.manifest.objects.find(o=>o.id===
    after.manifest.resources.find(r=>r.id===changedId).objectId).sizeBytes);
  assert.equal(sizes.metadataBytes+sizes.payloadBytes,wireBytes);
  const written=run('--out',packet,'--max-wire-bytes',String(wireBytes));
  assert.equal(statSync(packet).size,wireBytes);
  assert.equal(written.wireBytes,wireBytes);
  const limited=spawnSync(process.execPath,[...args,'--dry-run','--max-wire-bytes',String(wireBytes-1)],{encoding:'utf8'});
  assert.equal(limited.status,3);
  const error=JSON.parse(limited.stdout).error;
  assert.equal(error.details.reason,'Size');
  return {wireBytes,...sizes,oneByteBelow:error.details.reason};
}
