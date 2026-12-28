import {createHash} from 'node:crypto';
import {lstatSync,readFileSync,readdirSync} from 'node:fs';
import {join} from 'node:path';
import {Diagnostic,demand,version} from './common.mjs';
import {nativeBindings,writeBindings} from './native-module.mjs';

// 등록 정보와 호출을 분리한다. 모듈 정보를 읽는 것만으로 권한을 요청하거나 작업을 시작하지 않는다.
function registered(info) {
  demand(info.renderer==='document','PROJECT','모듈 등록 표는 문서 앱에서만 만듭니다.');
  const {storageId,origin,platformEvents,platformActions:actions,linkScheme,external,nativeModule}=info;
  const modules={};
  const configuration=[];
  function add(key,setting,entry){
    if(setting===undefined)return;
    modules[key]={api:version,permission:'none',lifetime:'session',...entry};
    configuration.push([key,setting]);
  }
  add('storage',storageId,{
    methods:['get','set','remove','clear'],invocation:'promise',failure:'exception',cancel:'none',
    thread:'storage',web:'IndexedDB',android:'spinonStorage',ios:'spinonStorage',
  });
  add('network',origin,{
    methods:['fetch'],invocation:'promise',failure:'exception',cancel:'signal',thread:'network',
    web:'fetch',android:'fetch',ios:'fetch',
  });
  add('state',platformEvents,{
    methods:['getPlatformState','subscribePlatformState'],invocation:'read-subscribe',failure:'exception',
    cancel:'unsubscribe',thread:'js',web:'visibility',android:'activity',ios:'application',
  });
  const action={methods:['platformButton','subscribePlatformAction'],invocation:'button',failure:'status',
    cancel:'unsubscribe',thread:'ui',lifetime:'screen',web:'unavailable'};
  add('selection',actions?.selection,{...action,android:'CLOCK_TICK',ios:'selectionChanged'});
  add('camera',actions?.cameraReason,{...action,permission:'camera',android:'CAMERA',ios:'AVCaptureDevice'});
  add('file',actions?.file,{
    ...action,methods:['fileButton','fileInput','subscribePickedFile'],permission:'user-selection',
    web:'fileInput',android:'ACTION_GET_CONTENT',ios:'UIDocumentPickerViewController',
  });
  add('incoming',linkScheme,{
    methods:['subscribe','close'],invocation:'router',failure:'router-error',cancel:'close',
    thread:'js',web:'location',android:'intent',ios:'url',
  });
  add('external',external,{
    methods:['href'],invocation:'link',failure:'no-navigation',cancel:'confirmation',thread:'ui',
    web:'anchor',android:'intent',ios:'openURL',
  });
  if(nativeModule){
    const {name,methods,id}=nativeModule;
    add('extension',id,{
      name,methods,id,invocation:'promise',failure:'code',cancel:'signal',thread:'worker',
      web:'unavailable',android:'cpp',ios:'cpp',
    });
  }
  // 설정값 대신 키 순서가 고정된 등록 내역의 지문만 보낸다.
  const registrationId=createHash('sha256').update(JSON.stringify([version,configuration])).digest('hex');
  return {modules,registrationId};
}

function literal(value){
  if(Array.isArray(value))return 'readonly ['+value.map(literal).join(', ')+']';
  if(value&&typeof value==='object'){
    return '{'+Object.entries(value).map(([key,item])=>'readonly '+key+': '+literal(item)+';').join(' ')+'}';
  }
  return JSON.stringify(value);
}

function bindings(info){
  const {modules,registrationId}=registered(info);
  const js=[
    'export const apiVersion='+JSON.stringify(version)+';',
    'export const registrationId='+JSON.stringify(registrationId)+';',
    'export const modules=Object.freeze('+JSON.stringify(modules)+');',
    'for(const entry of Object.values(modules)){',
    '  Object.freeze(entry.methods);',
    '  Object.freeze(entry);',
    '}',
    'export function getModule(kind,api){',
    "  if(api!==apiVersion) throw Object.assign(new Error('모듈 API 버전이 다릅니다.'),{code:'VERSION'});",
    "  if(typeof kind!=='string'||!Object.hasOwn(modules,kind)) throw Object.assign(new Error('등록되지 않은 모듈입니다.'),{code:'UNAVAILABLE'});",
    '  return modules[kind];',
    '}','',
  ].join('\n');
  const types=[
    'export declare const apiVersion: '+literal(version)+';',
    'export declare const registrationId: '+literal(registrationId)+';',
    'export declare const modules: '+literal(modules)+';',
    'export type ModuleKind = keyof typeof modules;',
    'export declare function getModule<K extends ModuleKind>(kind: K, api: typeof apiVersion): (typeof modules)[K];',
    '',
  ].join('\n');
  const files={'modules.mjs':js,'modules.d.mts':types};
  if(info.nativeModule)Object.assign(files,nativeBindings(info.nativeModule));
  return {files,registrationId,keys:Object.keys(modules)};
}

export function generateModuleBindings(out,info){
  const {files,registrationId,keys}=bindings(info);
  return {api:version,registrationId,modules:keys,files:writeBindings(out,files)};
}

// 지정한 폴더에서 생성물을 실행하지 않고 현재 프로젝트로 다시 만든 바이트와 비교한다.
export function verifyModuleBindings(dir,info){
  const {files}=bindings(info);
  try{
    if(!lstatSync(dir).isDirectory()||readdirSync(dir).length!==Object.keys(files).length)throw new Error();
    for(const [name,text] of Object.entries(files)){
      const path=join(dir,name);
      const stat=lstatSync(path);
      if(!stat.isFile()||stat.size!==Buffer.byteLength(text)||!readFileSync(path).equals(Buffer.from(text)))throw new Error();
    }
  }catch{
    throw new Diagnostic('PROJECT','현재 설정과 구현으로 bindings --modules를 실행한 새 폴더를 지정하세요.');
  }
}
