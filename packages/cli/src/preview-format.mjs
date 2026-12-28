import { createHash } from 'node:crypto';
import { lstatSync,readFileSync,readdirSync } from 'node:fs';
import { join } from 'node:path';
import { isDeepStrictEqual } from 'node:util';
import { demand, Diagnostic, expectedV8, root, version } from './common.mjs';
import { documentPreview } from './native.mjs';

const digest=bytes=>createHash('sha256').update(bytes).digest('hex');
const valid=(value)=>demand(value,'STALE','개발 앱과 번들의 대상·버전·내용을 확인하고 호스트를 다시 빌드하세요.');
export const maxPacket=13*1024*1024;

// 파일 경로와 원본 해시를 함께 묶는다. 디렉터리 순서와 수정 시각은 포함하지 않는다.
function treeHash(base,names) {
  const hash=createHash('sha256');
  function visit(name) {
    const path=join(base,name);
    const info=lstatSync(path);
    if (info.isDirectory()) {
      for (const item of readdirSync(path).sort()) visit(join(name,item));
    } else {
      valid(info.isFile());
      hash.update(JSON.stringify([name,digest(readFileSync(path))]));
    }
  }
  for (const name of names) visit(name);
  return hash.digest('hex');
}

export function profile(platform) {
  const architecture=platform==='ios'?'arm64':'arm64-v8a';
  demand(platform==='ios' || platform==='android','USAGE','미리보기에는 android나 ios가 필요합니다.');
  const native=treeHash(root,['Cargo.toml','Cargo.lock','crates','native/v8/src','native/v8/include','spikes/js-compat/counter-app/Info.plist','packages/cli/native',
    'spikes/js-compat/counter-app/build.sh','spikes/js-compat/counter-app/AndroidManifest.xml',
    'spikes/js-compat/counter-app/preview_trace.h','spikes/js-compat/counter-app/preview_v8.inc',
    'tools/android-ndk-version.txt','tools/v8/v8-revision.txt','packages/cli/src/native.mjs']);
  return {schemaVersion:1,platform,architecture,renderer:'document',engine:expectedV8,
    runtimeId:'preview:'+version+':'+native,hostAbi:1,nativeApi:1};
}

export function hostRecord(directory,target,pkg) {
  valid(pkg.app===(target.platform==='ios'?'Spinon.app':'Spinon.apk') && pkg.dev===true &&
    typeof pkg.id==='string' && /^dev\.spinon\.preview\.p[a-f0-9]{16}$/.test(pkg.id));
  return {target,id:pkg.id,app:pkg.app,sha256:treeHash(directory,[pkg.app,'preview.json'])};
}

export function openHost(directory,target) {
  try {
    const read=name=>{
      const path=join(directory,name);
      const info=lstatSync(path);
      valid(info.isFile() && info.size<=4096);
      return JSON.parse(readFileSync(path,'utf8'));
    };
    const pkg=read('preview.json');
    valid(isDeepStrictEqual(read('host.json'),hostRecord(directory,target,pkg)));
    return pkg;
  } catch (error) {
    if (error instanceof Diagnostic) throw error;
    throw new Diagnostic('PROJECT','사전 빌드한 호스트 폴더를 확인하세요.');
  }
}

// 셸과 스크립트는 호스트가 한 번에 읽는 SPN1 원본으로 전달한다.
export function encode(target,generation,bundle) {
  const packet=bundle.issue ? {target,generation,issue:bundle.issue} : {
    target,generation,document:documentPreview(bundle.shell,bundle.code).toString('base64')};
  const bytes=Buffer.from(JSON.stringify(packet));
  valid(bytes.length<=maxPacket);
  return {generation,bytes,tag:digest(bytes)};
}

export function decode(target,prior,bytes,tag) {
  valid(bytes.length<=maxPacket && digest(bytes)===tag);
  const text=b=>new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(b);
  try {
    const packet=JSON.parse(text(bytes));
    valid(packet && isDeepStrictEqual(target,packet.target) && Number.isSafeInteger(packet.generation) &&
      packet.generation>prior && Object.keys(packet).length===3);
    const {generation,issue,document}=packet;
    if (issue) {
      valid(['PROJECT','BUILD'].includes(issue));
      return {generation,issue};
    }
    valid(typeof document==='string');
    const input=Buffer.from(document,'base64');
    valid(input.toString('base64')===document && input.length>=12);
    const end=12+input.readUInt32BE(4);
    valid(end<=input.length && input.length===end+input.readUInt32BE(8));
    const shell=text(input.subarray(12,end)),code=text(input.subarray(end));
    valid(documentPreview(shell,code).equals(input));
    return {generation,shell,code};
  } catch {
    throw new Diagnostic('STALE','개발 번들 형식 또는 대상이 맞지 않습니다.');
  }
}
