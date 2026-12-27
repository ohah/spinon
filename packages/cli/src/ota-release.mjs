import { sign } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { digest } from './graph-files.mjs';

// 오프라인 개발용 발행 경계다. 개인 키는 호출자가 관리하고 산출물에는 공개하지 않는다.
export async function signLocalUpdate({directory,base,privateKey,keyId,channel,dataVersion,
  sequence,rollbackExpiresAt}) {
  const read = dir=>readFile(join(dir,'manifest.json'));
  const [current,previous] = await Promise.all([read(directory),read(base)]);
  const next = JSON.parse(current), prior = JSON.parse(previous);
  if (privateKey?.asymmetricKeyType!=='ed25519' || privateKey.type!=='private' ||
      ![keyId,channel,dataVersion,next.snapshotId,prior.snapshotId,next.applicationId,
        next.runtimeId,next.target?.platform,next.target?.architecture].every(s=>typeof s==='string' &&
        s && s===s.trim() && s.isWellFormed() && Buffer.byteLength(s)<=4096 && !/\p{Cc}/u.test(s)) ||
      next.graphSchemaVersion!==1 || prior.graphSchemaVersion!==1 || prior.snapshotId===next.snapshotId ||
      next.applicationId!==prior.applicationId || next.runtimeId!==prior.runtimeId ||
      next.target.platform!==prior.target?.platform || next.target.architecture!==prior.target?.architecture ||
      !Number.isSafeInteger(sequence) || sequence<=0 || !Number.isSafeInteger(sequence+1) ||
      !Number.isSafeInteger(rollbackExpiresAt) || rollbackExpiresAt<=Math.floor(Date.now()/1000)) {
    throw new TypeError('업데이트 대상·키·복구 조건을 확인하세요.');
  }
  const release={releaseSchemaVersion:1,keyId,channel,dataVersion,snapshotId:next.snapshotId,
    graphSha256:digest(current),baseSha256:digest(previous),sequence,rollbackSequence:sequence+1,
    rollbackExpiresAt};
  const body=Buffer.from(JSON.stringify(release));
  const signature=sign(null,Buffer.concat([Buffer.from('spinon-ota-release-v1\0'),body]),privateKey);
  await writeFile(join(directory,'release.json'),body,{flag:'wx'});
  await writeFile(join(directory,'release.sig'),signature,{flag:'wx'});
  return release;
}
