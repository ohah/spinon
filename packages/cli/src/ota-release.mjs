import { sign } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { lstat, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { digest } from './graph-files.mjs';

// Rust 설치기와 같은 원문 한도를 사용한다. 전송 묶음 전체의 한도와는 별개다.
const manifestLimit=4*1024*1024;
const releaseLimit=32*1024;

async function readManifest(dir){
  const path=join(dir,'manifest.json');
  const meta=await lstat(path);
  if(!meta.isFile())throw new TypeError('manifest.json은 링크가 아닌 일반 파일이어야 합니다.');
  const tooLarge=()=>new TypeError('manifest.json은 '+manifestLimit+'바이트까지 허용합니다.');
  if(meta.size>manifestLimit)throw tooLarge();
  const parts=[];
  let length=0;
  // end는 포함되는 위치다. 조회 후 길이가 달라져도 한 바이트까지만 더 읽는다.
  for await(const bytes of createReadStream(path,{end:manifestLimit})){
    length+=bytes.length;
    if(length>manifestLimit)throw tooLarge();
    parts.push(bytes);
  }
  const raw=Buffer.concat(parts,length);
  try{
    // BOM을 조용히 버리거나 잘못된 UTF-8을 대체 문자로 바꾸지 않는다.
    const text=new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(raw);
    return {raw,manifest:JSON.parse(text)};
  }catch(error){
    if(!(error instanceof TypeError || error instanceof SyntaxError))throw error;
    throw new TypeError('manifest.json에는 BOM 없이 올바른 UTF-8 JSON을 사용하세요.');
  }
}

// 오프라인 개발용 발행 경계다. 개인 키는 호출자가 관리하고 산출물에는 공개하지 않는다.
export async function signLocalUpdate({directory,base,privateKey,keyId,channel,dataVersion,
  sequence,rollbackExpiresAt}) {
  const {raw:current,manifest:next}=await readManifest(directory);
  const {raw:previous,manifest:prior}=await readManifest(base);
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
  if(body.length>releaseLimit)throw new TypeError('release.json은 '+releaseLimit+'바이트까지 허용합니다.');
  const signature=sign(null,Buffer.concat([Buffer.from('spinon-ota-release-v1\0'),body]),privateKey);
  await writeFile(join(directory,'release.json'),body,{flag:'wx'});
  await writeFile(join(directory,'release.sig'),signature,{flag:'wx'});
  return release;
}
