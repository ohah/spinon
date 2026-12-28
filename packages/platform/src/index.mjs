// 호스트가 기록한 마지막 값과 브라우저 문서의 현재 가시성을 직접 읽는다.
const stateKey=Symbol.for('spinon.platform.state');
const notifyKey=Symbol.for('spinon.platform.notify');
const listeners=new Set();
let last;
function sample() {
  const row=globalThis[stateKey];
  if (row===undefined && typeof window!=='undefined' && typeof document!=='undefined' && typeof document.visibilityState==='string') {
    const active=document.visibilityState==='visible';
    if (last?.platform==='web' && last.active===active) return last;
    return Object.freeze({platform:'web',active,safeArea:null,keyboardHeight:null});
  }
  if (!Array.isArray(row) || row.length!==8 || row[0]!==1 ||
      !['android','ios'].includes(row[1]) || typeof row[2]!=='boolean' ||
      !row.slice(3).every(value=>Number.isSafeInteger(value) && value>=0 && value<=100000000)) {
    throw new Error('호환되는 화면 상태 호스트가 없습니다. platformEvents를 확인하세요.');
  }
  const [,platform,active,...values]=row;
  const [top,right,bottom,left,keyboardHeight]=values.map(n=>n/1000);
  if (last?.platform===platform && last.active===active && last.keyboardHeight===keyboardHeight &&
      last.safeArea.top===top && last.safeArea.right===right &&
      last.safeArea.bottom===bottom && last.safeArea.left===left) return last;
  return Object.freeze({platform,active,safeArea:Object.freeze({top,right,bottom,left}),keyboardHeight});
}

export function getPlatformState() {
  return last=sample();
}
let published;
function notify() {
  const value=getPlatformState();
  if (value===published) return;
  published=value;
  for (const record of [...listeners]) {
    if (!listeners.has(record)) continue;
    try {record.run(value);} catch (error) {queueMicrotask(()=>{throw error;});}
  }
}

export function subscribePlatformState(run) {
  if (typeof run!=='function') throw new TypeError('상태를 받을 함수가 필요합니다.');
  if (!listeners.size) {
    published=getPlatformState();
    if (published.platform==='web') document.addEventListener('visibilitychange',notify);
    else {
      if (Object.hasOwn(globalThis,notifyKey)) throw new Error('기존 화면 상태 구독을 확인하세요.');
      Object.defineProperty(globalThis,notifyKey,{value:notify,configurable:true});
    }
  }
  const record={run};
  listeners.add(record);
  return ()=>{
    if (!listeners.delete(record) || listeners.size) return;
    if (published.platform==='web') document.removeEventListener('visibilitychange',notify);
    else if (globalThis[notifyKey]===notify) delete globalThis[notifyKey];
    published=undefined;
  };
}

const actionKey=Symbol.for('spinon.platform.action');
const results=new Set();
const statuses=[null,'requested','unavailable','granted','denied','restricted'];
function receive(kind,code) {
  if (kind===1 ? code!==1 && code!==2 : kind!==2 || ![2,3,4,5].includes(code)) return;
  const result=Object.freeze({action:kind===1?'selection':'camera',status:statuses[code]});
  for (const record of [...results]) {
    if (!results.has(record)) continue;
    try {record.run(result);} catch (error) {queueMicrotask(()=>{throw error;});}
  }
}

export function subscribePlatformAction(run) {
  if (typeof run!=='function') throw new TypeError('작업 결과를 받을 함수가 필요합니다.');
  if (!results.size) {
    if (Object.hasOwn(globalThis,actionKey)) throw new Error('기존 작업 결과 구독을 확인하세요.');
    Object.defineProperty(globalThis,actionKey,{value:receive,configurable:true});
  }
  const record={run};
  results.add(record);
  return ()=>{
    if (!results.delete(record) || results.size) return;
    if (globalThis[actionKey]===receive) delete globalThis[actionKey];
  };
}

// 모바일의 실제 버튼 입력은 호스트가 처리한다. 이 함수에는 OS 호출 경로가 없다.
export function platformButton(action) {
  if (action==='selection') return {id:'spinon-haptic-selection',onClick:()=>receive(1,2)};
  if (action==='camera') return {id:'spinon-camera-permission',onClick:()=>receive(2,2)};
  throw new TypeError('지원하지 않는 작업입니다.');
}

const fileKey=Symbol.for('spinon.platform.file');
const fileListeners=new Set();
const fileLimit=256*1024;
function publishFile(status,file=null) {
  const result=Object.freeze({status,file});
  for(const row of [...fileListeners]) {
    if (!fileListeners.has(row)) continue;
    try {row.run(result);} catch(error) {queueMicrotask(()=>{throw error;});}
  }
}

// 브라우저와 두 모바일 호스트에서 이름과 형식을 동일하게 제한한다.
function selected(name,bytes) {
  if (bytes.byteLength>fileLimit) return publishFile('too-large');
  if (!name || name.length>255 || name==='.' || name==='..' || /[\\/\0-\x1f\x7f]/.test(name)) name='file.bin';
  publishFile('selected',new File([bytes],name,{type:'application/octet-stream',lastModified:0}));
}

// 모바일 V8 호스트는 atob을 요구하지 않는다. 남은 비트와 패딩도 검증한다.
function decode(text,max) {
  if (typeof text!=='string' || text.length>Math.ceil(max/3)*4 || text.length%4) throw new TypeError();
  const alphabet='ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
  const end=text.length-(text.endsWith('==')?2:text.endsWith('=')?1:0);
  const bytes=new Uint8Array(Math.floor(end*6/8));
  if (bytes.length>max) throw new TypeError();
  let value=0,bits=0,offset=0;
  for (let i=0;i<end;i++) {
    const digit=alphabet.indexOf(text[i]);
    if (digit<0) throw new TypeError();
    value=value<<6|digit;
    bits+=6;
    if (bits>=8) {
      bits-=8;
      bytes[offset++]=value>>bits;
      value&=(1<<bits)-1;
    }
  }
  if (value!==0) throw new TypeError();
  return bytes;
}

function receiveFile(code,name,data) {
  if (code===1) {
    try {
      const label=new TextDecoder('utf-8',{fatal:true}).decode(decode(name,1024));
      selected(label,decode(data,fileLimit));
    } catch {publishFile('unavailable');}
  } else if (code===2) publishFile('unavailable');
  else if (code===3) publishFile('cancelled');
  else if (code===4) publishFile('too-large');
}

export function subscribePickedFile(run) {
  if (typeof run!=='function') throw new TypeError('파일을 받을 함수가 필요합니다.');
  if (!fileListeners.size) {
    if (Object.hasOwn(globalThis,fileKey)) throw new Error('기존 파일 구독을 확인하세요.');
    Object.defineProperty(globalThis,fileKey,{value:receiveFile,configurable:true});
  }
  const row={run};
  fileListeners.add(row);
  return ()=>{
    if (!fileListeners.delete(row) || fileListeners.size) return;
    if (globalThis[fileKey]===receiveFile) delete globalThis[fileKey];
  };
}

export function fileButton() {
  return {id:'spinon-file-picker',onClick:()=>publishFile('unavailable')};
}

// React의 파일 입력에는 cancel 이벤트를 직접 등록하고 해제한다.
function bindCancel(node) {
  if (!node) return;
  const cancel=()=>publishFile('cancelled');
  node.addEventListener('cancel',cancel);
  return ()=>node.removeEventListener('cancel',cancel);
}

export function fileInput() {
  return {
    type:'file',
    ref:bindCancel,
    async onChange({currentTarget:target}) {
      try {
        const file=target.files?.length===1?target.files[0]:null;
        target.value='';
        if (!file) return publishFile('unavailable');
        if (file.size>fileLimit) return publishFile('too-large');
        selected(file.name,await file.arrayBuffer());
      } catch {publishFile('unavailable');}
    },
  };
}
