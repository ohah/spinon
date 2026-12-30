import {lstatSync,realpathSync} from 'node:fs';
import {join} from 'node:path';
import {demand} from './common.mjs';

// CSS 원문의 상대 주소와 웹 출력의 경로에서 같은 구성 요소만 허용한다.
// 점, 퍼센트, 역슬래시를 해석하거나 운영체제의 경로로 먼저 정규화하지 않는다.
const folders=String.raw`(?:[a-z0-9_-]+/)*`;
export const pngName=folders+String.raw`[a-z0-9_-]{1,64}\.png`;
export const fontName=folders+String.raw`[a-zA-Z0-9_-]+\.ttf`;
const asset=new RegExp('^(?:'+pngName+'|'+fontName+')$');

export function validAsset(name) {
  return typeof name==='string' && asset.test(name) && !name.split('/').includes('node_modules');
}

export function styleAsset(root,name) {
  demand(validAsset(name),'BUILD','프로젝트 안의 그림 또는 글꼴 경로를 확인하세요.');
  let current=root;
  const parts=name.split('/');
  for (const folder of parts.slice(0,-1)) {
    current=join(current,folder);
    demand(lstatSync(current).isDirectory(),'BUILD','스타일 자원은 실제 하위 폴더에서만 읽을 수 있습니다.');
  }
  const file=join(current,parts.at(-1));
  // 대소문자를 구별하지 않는 볼륨에서도 소스와 웹 경로의 대소문자를 일치시킨다.
  demand(realpathSync.native(file)===file,'BUILD','스타일 자원의 원본 경로와 이름을 확인하세요.');
  return file;
}
