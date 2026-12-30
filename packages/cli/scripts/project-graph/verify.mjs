import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {digest} from '../../src/graph-files.mjs';
import {project} from './fixture.mjs';
import {checkGraph} from './checks.mjs';

const input=Object.fromEntries(Object.entries(project).map(([name,bytes])=>[name,digest(bytes)]));
const read=name=>JSON.parse(readFileSync(join(process.argv[2],name+'.json')));
const before=read('before'),after=read('after');
for(const data of [before,after]){
  assert.deepEqual(data.input,input);
  assert.equal(data.matrix.length,6);
}
const missing={code:'BUILD',file:'routes.js',line:2,column:30};
// 고정한 여섯 빌드의 웹 파일 목록과 모바일 매니페스트를 입력 순서대로 검사한다.
const fingerprints=[
  '65ebfce120724a75b5bb816bf8d1a894c060b0afa3c35bf26c738ab2747bef91',
  '3e44921884f26cfeceba7ac588f30f485c5e44de39d395706f9e9a52b7669fd8',
  '0f5643a5f62e56dc6d15c6259a07b0dccba2fa98af01d2ff418de3d0d527f9e6',
  'd01b693822ab1ef412b9d144d56f84a6b101f9f7186d29029f386764df019a3a',
  'ac760fe16ab517cc2bfb1b3305a2cb48441d1e71d356cefcacccea8d4f84eb9c',
  '239ac288296ff973fe0675af43521a69a63d887e537ff81f5a956b019491132f',
];
let i=0;
for(const bundler of ['vite','rspack'])for(const platform of ['web','android','ios']){
  const initial=before.matrix[i],current=after.matrix[i];
  const rspack=bundler==='rspack',web=platform==='web';
  assert.equal(digest(JSON.stringify(initial.artifacts)),fingerprints[i++]);
  assert.deepEqual(initial,{bundler,platform,projectGraph:null,artifacts:current.artifacts,
    missing:rspack?{...missing,line:null,column:null}:missing});
  assert.deepEqual(current,{bundler,platform,artifacts:initial.artifacts,projectGraph:current.projectGraph,missing});
  checkGraph(current.projectGraph,bundler,platform,rspack?'chunk-2.js':web?'chunk-Dj19inKL.js':'chunk-B3QNYDwM.js');
}
console.log('두 번들러의 세 대상에서 원본 요청과 최종 출력, 실패 위치 일치');
