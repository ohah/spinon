// 로컬 Rust 발행기와 CLI 사이의 응답이다. 알 수 없는 원문이나 경로는 진단에 싣지 않는다.
import {Diagnostic} from './common.mjs';
import {parseOtaText} from './ota-json.mjs';

const object=value=>value!==null&&typeof value==='object'&&!Array.isArray(value);
function fields(value,keys){
  return object(value)&&Object.keys(value).length===keys.length&&keys.every(k=>Object.hasOwn(value,k));
}
const count=n=>Number.isSafeInteger(n)&&n>=0;
// parseOtaJson이 부호·표기·u64 범위를 확인한 숫자에만 쓴다.
const wide=n=>Number.isInteger(n)&&n>=0;
const counts=(v,keys)=>keys.every(k=>count(v[k]));
const id=s=>typeof s==='string'&&s.length>0&&Buffer.byteLength(s)<=4096&&
  !/^\p{White_Space}|\p{White_Space}$|\p{Cc}/u.test(s);

// Rust의 transfer::MAX_WIRE와 spinon_graph::MAX_TOTAL은 서로 다른 양이다.
export const maxWire=264*1024*1024;
const maxGraph=256*1024*1024;
const summary=['wireBytes','fetchedObjects','reusedObjects','gzipObjects','fetchedBytes'];
const parts=['metadataBytes','payloadBytes','reusedBytes','targetBytes','gzipSavingsBytes'];
function transfer(d,measure){
  const keys=['snapshotId',...summary];
  if(measure)keys.push('sizes');
  if(!fields(d,keys)||!id(d.snapshotId)||!counts(d,summary)||d.wireBytes===0||
    d.wireBytes>maxWire||d.fetchedBytes>maxGraph||d.gzipObjects>d.fetchedObjects)return false;
  if(!measure)return true;
  const s=d.sizes;
  return fields(s,parts)&&counts(s,parts)&&s.targetBytes<=maxGraph&&
    s.metadataBytes+s.payloadBytes===d.wireBytes&&
    s.payloadBytes+s.gzipSavingsBytes===d.fetchedBytes&&s.reusedBytes+d.fetchedBytes===s.targetBytes;
}

function matches(d,command,apply){
  if(!object(d))return false;
  switch(command){
    case 'gc-local':
      return fields(d,['applied','targets','graphs','objects','logicalBytes'])&&
        d.applied===apply&&counts(d,['targets','graphs','objects'])&&wide(d.logicalBytes)&&
        d.targets>=1&&d.targets<=256;
    case 'publish-local':
      return fields(d,['baseSnapshotId','snapshotId','sequence','writtenObjects','reusedObjects','affectedScope'])&&
        id(d.baseSnapshotId)&&id(d.snapshotId)&&d.baseSnapshotId!==d.snapshotId&&
        counts(d,['writtenObjects','reusedObjects'])&&wide(d.sequence)&&d.sequence>0&&d.affectedScope==='app';
    case 'pull-local':
      if(d.updated===false)return fields(d,['updated','snapshotId'])&&d.snapshotId===null;
      return d.updated===true&&fields(d,['updated','snapshotId','fetchedObjects','reusedObjects'])&&
        id(d.snapshotId)&&counts(d,['fetchedObjects','reusedObjects']);
    case 'measure-local':return transfer(d,true);
    case 'pack-local':
    case 'unpack-stdin':return transfer(d,false);
    default:return false;
  }
}

const failures=['Size','Busy','Format','Signature','Replay','Incompatible','Integrity',
  'Expired','InsufficientSpace','State','Stale','BuiltinFailed'];
const graph=/^Graph\((?:Format|Version|Incompatible|Identifier|Duplicate|Reference|Module|Unreachable|Limit|ReusedSnapshot|Integrity)\)$/;
// std::io::ErrorKind의 이름만 허용한다. OS 메시지와 경로를 포함하지 않는다.
const ioKinds=[
  'NotFound','PermissionDenied','ConnectionRefused','ConnectionReset','HostUnreachable','NetworkUnreachable',
  'ConnectionAborted','NotConnected','AddrInUse','AddrNotAvailable','NetworkDown','BrokenPipe','AlreadyExists',
  'WouldBlock','NotADirectory','IsADirectory','DirectoryNotEmpty','ReadOnlyFilesystem','FilesystemLoop',
  'StaleNetworkFileHandle','InvalidInput','InvalidData','TimedOut','WriteZero','StorageFull','NotSeekable',
  'QuotaExceeded','FileTooLarge','ResourceBusy','ExecutableFileBusy','Deadlock','CrossesDevices','TooManyLinks',
  'InvalidFilename','ArgumentListTooLong','Interrupted','Unsupported','UnexpectedEof','OutOfMemory','InProgress',
  'TooManyOpenFiles','InputOutputError','Other','Uncategorized',
];
const io=new Set(ioKinds.flatMap(k=>['Io('+k+')','Graph(Read('+k+'))']));

export function storageFull(error){
  return error?.code==='ENOSPC'||error?.code==='EDQUOT';
}

export function failed(reason,exitCode){
  const details={reason};
  if(Number.isSafeInteger(exitCode)&&exitCode>=0)details.exitCode=exitCode;
  throw new Diagnostic('TOOLCHAIN','Rust 발행 도구의 실행 상태와 응답을 확인하세요.',details);
}

// 실행을 자동 반복하지 않는다. 응답을 잃기 전에 저장소가 바뀌었을 수 있다.
export function checkExecution(error){
  if(typeof error==='string'){
    switch(error){
      case 'ENOENT':
      case 'EACCES':failed('Unavailable');break;
      case 'ETIMEDOUT':failed('Timeout');break;
      case 'ENOBUFS':failed('OutputLimit');break;
      case 'INTERRUPTED':failed('Interrupted');break;
      default:failed('Execution');
    }
  }
}

// 경로와 스냅샷 이름에서 깨진 바이트를 U+FFFD로 치환하지 않는다.
// BOM도 원문에 남겨 JSON의 공백 규칙을 따른다.
export function publisherText(bytes,reason,exitCode){
  try{return new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(bytes);}
  catch{failed(reason,exitCode);}
}

export function publisherReport({ok,out,error},command,apply=false){
  checkExecution(error);
  if(typeof out!=='string')out=publisherText(out,'InvalidJson',error);
  if(!/[^ \t\r\n]/.test(out))failed('EmptyReport',error);
  let report;
  try{report=parseOtaText(out);}
  catch{
    // 깨진 JSON과 JSON 문법은 맞지만 중복 키·정수가 아닌 값이 든 응답을 구분한다.
    try{JSON.parse(out);}catch{failed('InvalidJson',error);}
    failed('InvalidReport',error);
  }
  if(ok&&error===0&&fields(report,['ok','data'])&&report.ok===true&&matches(report.data,command,apply)){
    // 부동소수점으로 반올림한 u64를 화면이나 다음 CLI에 전달하지 않는다.
    const key=command==='publish-local'?'sequence':command==='gc-local'?'logicalBytes':null;
    if(key&&!Number.isSafeInteger(report.data[key])){
      const exact=JSON.parse(out,(k,v,ctx)=>k===key?JSON.rawJSON(ctx.source):v);
      report.data[key]=exact.data[key];
    }
    return report;
  }
  if(!ok&&error===1&&fields(report,['ok','error'])&&report.ok===false&&typeof report.error==='string'&&
    (failures.includes(report.error)||graph.test(report.error)||io.has(report.error)))return report;
  failed('InvalidReport',error);
}
