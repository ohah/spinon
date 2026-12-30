import {lstatSync,realpathSync} from 'node:fs';
import {join} from 'node:path';
import {demand} from './common.mjs';
import {digest} from './graph-files.mjs';

// 원본 주소의 선두에 있는 상대 이동만 허용한다. 파일 시스템의 경로로 먼저 정규화하면
// 빈 구간, 중간에 끼워 넣은 점이나 경계를 벗어난 이동을 구분할 수 없다.
const folders=String.raw`(?:[a-z0-9_-]+/)*`;
const prefix=String.raw`(?:\./|(?:\.\./)+)?`;
const css=folders+String.raw`[a-z0-9_-]{1,64}\.css`;
const png=folders+String.raw`[a-z0-9_-]{1,64}\.png`;
const ttf=folders+String.raw`[a-zA-Z0-9_-]+\.ttf`;
export const cssName=prefix+css,pngName=prefix+png,fontName=prefix+ttf;
const asset=new RegExp('^(?:'+png+'|'+ttf+')$');
const stylesheet=new RegExp('^'+css+'$');
const moduleName=new RegExp('^'+folders+String.raw`[a-z0-9_-]{1,60}\.module\.css$`);

function valid(name,pattern) {
  return typeof name==='string' && pattern.test(name) && !name.split('/').includes('node_modules');
}
export const validAsset=name=>valid(name,asset);
export const validStyle=name=>valid(name,stylesheet);
export const validModule=name=>valid(name,moduleName);

export function relativeStyle(file,request) {
  const parts=file.split('/');
  parts.pop();
  const up=request.match(/^(?:\.\.\/)+/)?.[0].length??0;
  if (up>parts.length*3) return;
  parts.length-=up/3;
  parts.push(request.slice(up || (request.startsWith('./')?2:0)));
  return parts.join('/');
}

// 모바일 형식 1은 확장자 앞에 소문자·숫자·밑줄·하이픈 64자까지 받는다.
export function styleId(file,web=false) {
  if (!web && file.includes('/')) return 'sps-'+digest(file).slice(0,60)+'.css';
  return file.replace(/([^/]+)\.module\.css$/,'spm-$1.css');
}

export function styleFile(root,name) {
  demand(name==='App.css' || validStyle(name) || validModule(name) || validAsset(name),
    'BUILD','프로젝트 안의 스타일과 자원 경로를 확인하세요.');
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
