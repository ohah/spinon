// 예전 기록은 저장 당시와 같은 가드로 다시 빌드한다. 설치된 패키지는 바꾸지 않는다.
import assert from 'node:assert/strict';
import {copyFileSync,cpSync,mkdirSync,readFileSync,symlinkSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../../src/graph-files.mjs';

const packages=fileURLToPath(new URL('../../../../',import.meta.url));
const original=new URL('./original.mjs',import.meta.url);
export const originalHash='23c1b44e6a6d90960d8c8fd97ec878a047c351dc599a35b7f1c8056ca1b89c03';

export function originalCli(temp){
  assert.equal(digest(readFileSync(original)),originalHash);
  const tree=join(temp,'archive','packages');
  const cli=join(tree,'cli');
  const platform=join(tree,'platform');
  mkdirSync(cli,{recursive:true});
  symlinkSync(join(packages,'../tools'),join(tree,'../tools'),'dir');
  copyFileSync(join(packages,'cli/package.json'),join(cli,'package.json'));
  // Rspack은 로더의 실제 경로로 모듈을 정렬한다. 같은 로더를 원래 위치에서 읽는다.
  const loaders=['rspack-component.cjs','rspack-source.cjs'];
  const source=join(packages,'cli/src');
  cpSync(source,join(cli,'src'),{recursive:true,filter:path=>!loaders.some(f=>path===join(source,f))});
  for(const loader of loaders)symlinkSync(join(source,loader),join(cli,'src',loader));
  symlinkSync(join(packages,'cli/node_modules'),join(cli,'node_modules'),'dir');
  symlinkSync(join(packages,'react'),join(tree,'react'),'dir');
  mkdirSync(join(cli,'src/node_modules/@spinon'),{recursive:true});
  cpSync(join(packages,'platform/src'),join(platform,'src'),{recursive:true});
  copyFileSync(join(packages,'platform/package.json'),join(platform,'package.json'));
  copyFileSync(original,join(platform,'src/touch.mjs'));
  symlinkSync(platform,join(cli,'src/node_modules/@spinon/platform'),'dir');
  return join(cli,'src/main.mjs');
}
