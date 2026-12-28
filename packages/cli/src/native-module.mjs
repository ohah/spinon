import {createHash} from 'node:crypto';
import {lstatSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {Diagnostic,demand,version} from './common.mjs';

const valid=name=>typeof name==='string' && /^[a-z][A-Za-z0-9]{0,47}$/.test(name);
function source(directory,name) {
  demand(typeof name==='string' && /^[a-zA-Z][a-zA-Z0-9_-]{0,63}\.cpp$/.test(name),
    'PROJECT','프로젝트 루트에 있는 C++ 파일 이름을 사용하세요.');
  const path=join(directory,name);
  try {
    const stat=lstatSync(path);
    if (!stat.isFile() || !stat.size || stat.size>262144) throw new Error();
    const data=readFileSync(path);
    if (data.includes(0) || data.length!==stat.size) throw new Error();
    return new TextDecoder('utf-8',{fatal:true}).decode(data);
  } catch {throw new Diagnostic('PROJECT','모듈은 256 KiB 이하의 UTF-8 일반 파일이어야 합니다.');}
}

export function nativeModuleInfo(directory,spec) {
  const {name,api,methods,permissions,android,ios}=spec ?? {};
  demand(api===version && valid(name) && Object.keys(spec).length===6 &&
    Array.isArray(permissions) && !permissions.length && Array.isArray(methods) &&
    methods.length && methods.length<=32 && methods.every(valid) && new Set(methods).size===methods.length,
    'PROJECT','모듈의 이름·메서드·플랫폼·API 버전과 빈 권한 목록을 확인하세요.');
  const sources={android:source(directory,android),ios:source(directory,ios)};
  const id=createHash('sha256').update(JSON.stringify([name,api,methods,sources])).digest('hex');
  return {name,api,methods,id,sources};
}

export function nativeBindings(mod) {
  demand(mod,'PROJECT','nativeModule을 설정한 문서 앱에서만 바인딩을 만듭니다.');
  const {methods,id}=mod;
  const js=[
    "import {invokeNative} from '@spinon/platform/native';",
    'const methods='+JSON.stringify(methods)+';',
    'export const moduleId='+JSON.stringify(id)+';',
    'export function call(method,input,options) {',
    '  return invokeNative(moduleId,methods,method,input,options);',
    '}','',
  ].join('\n');
  const types=[
    'export type Method = '+methods.map(arg=>JSON.stringify(arg)).join(' | ')+';',
    'export declare const moduleId: '+JSON.stringify(id)+';',
    'export declare function call(method: Method, input: string, options?: {signal?: AbortSignal}): Promise<string>;',
    '',
  ].join('\n');
  return {'native.mjs':js,'native.d.mts':types};
}

export function writeBindings(out,contents) {
  const files=Object.keys(contents);
  try {
    mkdirSync(out,{mode:0o700});
    for (const file of files) {
      writeFileSync(join(out,file),contents[file],{flag:'wx'});
    }
  } catch {throw new Diagnostic('PROJECT','바인딩에 사용할 새 출력 폴더를 확인하세요.');}
  return files;
}

export function generateBindings(out,mod) {
  const files=writeBindings(out,nativeBindings(mod));
  const {name,api,methods,id}=mod;
  return {name,api,methods,id,files};
}

// 사용자가 작성한 소스와 생성한 등록 정보를 별도 번역 단위로 컴파일한다.
export function stageNativeModule(work,platform,mod) {
  const path=join(work,'extension.cpp');
  const keys=mod.methods.map(name=>'method=='+JSON.stringify(name)).join(' || ');
  writeFileSync(path,mod.sources[platform],{flag:'wx'});
  const registry=[
    '#pragma once',
    'inline constexpr char module_id[]="'+mod.id+'";',
    'inline bool registered(std::string_view method) { return '+keys+'; }','',
  ].join('\n');
  writeFileSync(join(work,'extension_registry.h'),registry,{flag:'wx'});
  return path;
}
