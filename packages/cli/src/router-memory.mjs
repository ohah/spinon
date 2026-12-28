import { createHash } from 'node:crypto';
import MagicString from 'magic-string';
import { demand } from './common.mjs';

// 알려진 모바일용 ESM에서만 브라우저 판정과 개발 도구의 전역 참조를 제외한다.
const vue={
  name:'Vue Router 4.6.5',
  fingerprint:'588be7f6a4df1fa5d3e6e71c93dce1fbf5d2b73c30f14a3f396bb15407f798b3',
  probe:'typeof document !== "undefined"',replacement:'false',
};
export const tanStackModule=/\/node_modules\/@tanstack\/router-core\/dist\/esm\/router\.js$/;
const tanStack={
  name:'TanStack Router Core 1.173.1',
  fingerprint:'088c1bea5ae1d232b907403b9389b4a814c86707d3d0be15c139bd4df7e2f3f8',
  probe:'if (!(isServer ?? typeof document === "undefined")) self.__TSR_ROUTER__ = this;',
  replacement:'void 0;',
};
export function adaptRouter(code,id,framework) {
  const rule=framework==='vue' && /\/vue-router\/dist\/devtools-[\w-]+\.mjs$/.test(id)?vue:
    !framework && tanStackModule.test(id)?tanStack:undefined;
  if (!rule) return;
  const {probe,replacement,fingerprint,name}=rule;
  const index=code.indexOf(probe);
  demand(index>=0 && index===code.lastIndexOf(probe) &&
    createHash('sha256').update(code).digest('hex')===fingerprint,
    'BUILD','모바일 '+name+'의 검증된 ESM이 필요합니다.');
  const source=new MagicString(code);
  source.overwrite(index,index+probe.length,replacement);
  return {code:source.toString(),map:source.generateMap({source:id,includeContent:true,hires:true})};
}
