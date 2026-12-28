const maxBytes = 256 * 1024;
const maxStored = 1024 * 1024;
const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
const invalid = () => new TypeError('지원하는 정적 PNG 응답이 아닙니다');

function source(bytes) {
  const parts = [];
  let part = '';
  for (let i=0; i<bytes.length; i+=3) {
    const word = (bytes[i]<<16) | (bytes[i+1]<<8) | bytes[i+2];
    part += alphabet[word>>>18] + alphabet[word>>>12 & 63] +
      (i+1<bytes.length ? alphabet[word>>>6 & 63] : '=') +
      (i+2<bytes.length ? alphabet[word & 63] : '=');
    if (part.length === 4096) {
      parts.push(part);
      part = '';
    }
  }
  return 'data:image/png;base64,' + parts.join('') + part;
}

// 색상 프로필·애니메이션과 알 수 없는 청크는 디코드 전에 제외한다.
function dimensions(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const u32 = at => view.getUint32(at);
  if (bytes.length<57 || u32(0)!==0x89504e47 || u32(4)!==0x0d0a1a0a) throw invalid();
  const width=u32(16), height=u32(20);
  if (!width || !height || width>1024 || height>1024 || bytes[24]!==8 ||
      ![2,6].includes(bytes[25]) || bytes[26] || bytes[27] || bytes[28]) throw invalid();
  const compressed=globalThis.spinon ? null : new Uint8Array(bytes.length);
  let payload=0;
  for (let pos=8; pos+12<=bytes.length;) {
    const length=u32(pos), type=u32(pos+4), end=pos+8+length;
    if (end+4>bytes.length) throw invalid();
    let crc=-1;
    for (let i=pos+4;i<end;i++) {
      crc ^= bytes[i];
      for (let k=0;k<8;k++) crc = crc>>>1 ^ (crc&1 ? 0xedb88320 : 0);
    }
    if ((~crc>>>0)!==u32(end)) throw invalid();
    if (pos===8) {
      if (type!==0x49484452 || length!==13) throw invalid();
    } else if (type===0x49444154) {
      compressed?.set(bytes.subarray(pos+8,end),payload);
      payload+=length;
    } else if (type===0x49454e44 && !length && payload && end+4===bytes.length) {
      return {width,height,compressed:compressed?.subarray(0,payload)};
    } else throw invalid();
    pos=end+4;
  }
  throw invalid();
}

// Chrome에서 손상된 압축 본문도 Image.decode()가 성공할 수 있다.
// 작은 조각으로 공급하고 복원된 행의 길이와 필터 번호를 함께 확인한다.
async function verifyRows(compressed,stride,height) {
  let pos=0;
  const source=new ReadableStream({pull(controller) {
    if (pos===compressed.length) return controller.close();
    const bytes=compressed.subarray(pos,pos+1024);
    pos+=bytes.length;
    controller.enqueue(bytes);
  }});
  const reader=source.pipeThrough(new DecompressionStream('deflate')).getReader();
  let size=0;
  try {
    for (;;) {
      const {done,value}=await reader.read();
      if (done) break;
      if (size+value.length>stride*height) throw invalid();
      for (let i=(stride-size%stride)%stride;i<value.length;i+=stride) {
        if (value[i]>4) throw invalid();
      }
      size+=value.length;
    }
    if (size!==stride*height) throw invalid();
  } catch {
    await reader.cancel().catch(()=>{});
    throw invalid();
  } finally { reader.releaseLock(); }
}

async function decode(bytes) {
  const {width,height,compressed}=dimensions(bytes);
  if (!compressed) {
    if (globalThis.spinon.__internal?.validatePng?.(bytes)!==true) throw invalid();
    return source(bytes);
  }
  await verifyRows(compressed,1+width*(bytes[25]===2?3:4),height);
  const image=new Image();
  const url=source(bytes);
  image.src=url;
  try { await image.decode(); } catch { throw invalid(); }
  if (image.naturalWidth!==width || image.naturalHeight!==height) throw invalid();
  return url;
}

async function read(response) {
  const length=response.headers.get('content-length');
  if (response.status!==200 || response.headers.get('content-type')?.trim().toLowerCase()!=='image/png' ||
      (length!==null && (!/^\d+$/.test(length) || Number(length)>maxBytes)) || !response.body) {
    await response.body?.cancel();
    throw invalid();
  }
  const reader=response.body.getReader();
  const bytes=new Uint8Array(maxBytes);
  let used=0;
  try {
    for (;;) {
      const {value,done}=await reader.read();
      if (done) return bytes.subarray(0,used);
      if (value.length>maxBytes-used) {
        await reader.cancel();
        throw invalid();
      }
      bytes.set(value,used);
      used+=value.length;
    }
  } finally {
    reader.releaseLock();
  }
}

// 공개된 불변 파일에 한해서만 세션 안에서 잠시 재사용한다.
function lifetime(headers) {
  const policy=headers.get('cache-control')||'';
  const match=/^public,\s*max-age=(\d{1,9}),\s*immutable$/i.exec(policy);
  const age=headers.get('age')??'0';
  if (!match || !/^\d{1,9}$/.test(age) || headers.has('vary')) return 0;
  return Math.min(300,Math.max(0,Number(match[1])-Number(age)))*1000;
}

export function createPngCache(origin) {
  if (typeof origin!=='string' || origin.length>2048) throw new TypeError('PNG 출처가 잘못됐습니다');
  const base=new URL(origin);
  if (base.origin!==origin || !(base.protocol==='https:' ||
    base.protocol==='http:' && base.hostname==='127.0.0.1' && base.port && base.port!=='0')) {
    throw new TypeError('PNG 출처가 잘못됐습니다');
  }
  const stored=new Map(), pending=new Map();
  let size=0;

  function forget(url) {
    size-=stored.get(url).src.length;
    stored.delete(url);
  }

  function finish(url,entry,result,error) {
    if (pending.get(url)!==entry) return;
    pending.delete(url);
    if (result && result.until>performance.now()) {
      while (stored.size>=8 || size+result.src.length>maxStored) forget(stored.keys().next().value);
      stored.set(url,result);
      size+=result.src.length;
    }
    for (const waiter of entry.waiters) {
      waiter.detach();
      if (result) waiter.resolve(result.src);
      else waiter.reject(error);
    }
    entry.waiters.clear();
  }

  async function download(url,signal) {
    const start=performance.now();
    const response=await fetch(url,{signal,credentials:'omit',redirect:'error',cache:'no-store'});
    const until=start+lifetime(response.headers);
    const bytes=await read(response);
    signal.throwIfAborted();
    return {src:await decode(bytes),until};
  }

  async function load(path,{signal}={}) {
    if (typeof path!=='string' || path.length>2048 || !/^\/[a-zA-Z0-9_./-]+$/.test(path) ||
        path.includes('//') || path.split('/').some(p=>p==='.' || p==='..')) throw new TypeError('PNG 경로가 잘못됐습니다');
    if (signal!==undefined && !(signal instanceof AbortSignal)) throw new TypeError('취소 신호가 잘못됐습니다');
    signal?.throwIfAborted();
    const url=origin+path;
    const item=stored.get(url);
    if (item) {
      if (item.until>performance.now()) {
        stored.delete(url);
        stored.set(url,item);
        return item.src;
      }
      forget(url);
    }
    let entry=pending.get(url);
    if (!entry) {
      if (pending.size>=8) throw new RangeError('PNG 요청은 8개까지입니다');
      entry={controller:new AbortController(),waiters:new Set()};
      pending.set(url,entry);
      download(url,entry.controller.signal).then(
        result=>finish(url,entry,result),error=>finish(url,entry,null,error));
    }
    if (entry.waiters.size>=64) throw new RangeError('같은 PNG의 대기 요청은 64개까지입니다');
    return new Promise((resolve,reject)=>{
      const waiter={resolve,reject,detach:()=>signal?.removeEventListener('abort',cancel)};
      function cancel() {
        if (!entry.waiters.delete(waiter)) return;
        waiter.detach();
        reject(signal.reason);
        if (!entry.waiters.size && pending.get(url)===entry) {
          pending.delete(url);
          entry.controller.abort();
        }
      }
      entry.waiters.add(waiter);
      signal?.addEventListener('abort',cancel,{once:true});
    });
  }

  function clear() {
    stored.clear();
    size=0;
    for (const [url,entry] of [...pending]) {
      finish(url,entry,null,new DOMException('PNG 캐시를 비웠습니다','AbortError'));
      entry.controller.abort();
    }
  }
  return {load,clear};
}
