import { lstatSync, readFileSync } from 'node:fs';
import {parseOtaJson} from './ota-json.mjs';
import { demand, Diagnostic } from './common.mjs';
import { wireBudget } from './publisher.mjs';

// 허용한 공개 필드만 직렬화한다. 설정 원문과 서명키는 패키지에 복사하지 않는다.
export function readPolicy(path,platform,applicationId,runtimeId,options={}) {
  const limit=options['max-wire-bytes']===undefined ? undefined : wireBudget(options);
  const staging=options['max-staging-bytes'];
  if(staging!==undefined){
    demand(typeof staging==='string' && /^(?:0|[1-9][0-9]{0,19})$/.test(staging) && BigInt(staging)<(1n<<64n),
      'USAGE','--max-staging-bytes는 0~18446744073709551615 사이의 정수여야 합니다.');
  }
  const invalid = new Diagnostic('PROJECT','서명 앱의 대상과 공개키 설정을 확인하세요.');
  let policy;
  try {
    const meta=lstatSync(path);
    if (!meta.isFile() || meta.size>32768) throw invalid;
    const raw=readFileSync(path);
    if(raw.length>32768)throw invalid;
    policy=parseOtaJson(raw);
  } catch { throw invalid; }
  const architecture={android:'arm64-v8a',ios:'arm64'}[platform];
  if (!architecture || !policy || policy.applicationId!==applicationId || policy.platform!==platform ||
      policy.architecture!==architecture || policy.runtimeId!==runtimeId || policy.feature!=='main') throw invalid;
  const {feature,keyId,channel,dataVersion,publicKey}=policy;
  const config={applicationId,platform,architecture,runtimeId,feature,keyId,channel,dataVersion,publicKey};
  if (Object.keys(policy).length!==Object.keys(config).length ||
      ![applicationId,runtimeId,keyId,channel,dataVersion].every(s=>typeof s==='string' && s && s.trim()===s &&
        s.isWellFormed() && !/\p{Cc}/u.test(s) && Buffer.byteLength(s)<=4096) ||
      !Array.isArray(publicKey) || publicKey.length!==32 ||
      !publicKey.every(v=>Number.isInteger(v) && v>=0 && v<=255)) throw invalid;
  // 공유하는 발행 대상 설정의 필드 검사가 끝난 뒤 앱에만 넣는다.
  if (limit!==undefined) config.maxWireBytes=limit;
  // 설치기가 받는 u64 전체 범위를 JS의 부동소수점 반올림 없이 보존한다.
  if (staging!==undefined) config.maxStagingBytes=JSON.rawJSON(staging);
  return JSON.stringify(config);
}
