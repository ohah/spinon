import { createHash } from 'node:crypto';
import MagicString from 'magic-string';
import { demand } from './common.mjs';

// Vue Router 4.6.5는 document 존재만으로 브라우저를 판정한다.
// 이 버전의 해당 ESM에서만 판정값을 바꾼다. 앱의 문서와 History 전역에는 손대지 않는다.
const fingerprint='588be7f6a4df1fa5d3e6e71c93dce1fbf5d2b73c30f14a3f396bb15407f798b3';
export function adaptRouter(code,id) {
  if (!/\/vue-router\/dist\/devtools-[\w-]+\.mjs$/.test(id)) return;
  const probe='typeof document !== "undefined"';
  const index=code.indexOf(probe);
  demand(index>=0 && index===code.lastIndexOf(probe) &&
    createHash('sha256').update(code).digest('hex')===fingerprint,
    'BUILD','모바일 Vue Router는 4.6.5의 검증된 ESM이 필요합니다.');
  const source=new MagicString(code);
  source.overwrite(index,index+probe.length,'false');
  return {code:source.toString(),map:source.generateMap({source:id,includeContent:true,hires:true})};
}
