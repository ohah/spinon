R"SPINONJS(
const blobs = new WeakMap(), files = new WeakMap(), forms = new WeakMap();
const blob = target => blobs.get(target) || fail();
const file = target => files.get(target) || fail();
const form = target => forms.get(target) || fail();
const uuid = globalThis.crypto?.randomUUID.bind(globalThis.crypto);
const wellFormed = Function.call.bind(String.prototype.toWellFormed);
const usv = value => wellFormed(string(value));
// 전송·스트림 한도와 별도로 단일 메모리 본문을 만들 때 적용한다.
const maxMemoryBody=8*1024*1024, maxBodyParts=4096;
// 같은 ArrayBuffer를 넘기거나 부분 뷰로 보관해도 한 슬롯만 사용한다.
const ownerIds=new WeakMap();
const getOwner=Function.call.bind(WeakMap.prototype.get,ownerIds);
const setOwner=Function.call.bind(WeakMap.prototype.set,ownerIds);
const bufferLength=intrinsicGet(ArrayBuffer.prototype,'byteLength');
function holdBody(owner,size) {
  const current=getOwner(owner)??0;
  if (!current && !size) return;
  const next=resizeBody(owner,current,size);
  if (next===undefined) throw new RangeError('세션 본문 합계 또는 보관 수 초과');
  if (current!==next) setOwner(owner,next);
}
function holdBytes(bytes) {
  if (bytes!==null) {
    const buffer=arrayAccess[0](bytes);
    holdBody(buffer,bufferLength(buffer));
  }
  return bytes;
}
function bodyCapacity(n,remaining=maxMemoryBody) {
  if (n>remaining) throw new RangeError('메모리 본문 크기 또는 조각 수 초과');
  return n;
}
// 문자열을 큰 임시 버퍼에 복사하기 전에 UTF-8 크기를 센다.
function bodyLength(s,remaining=maxMemoryBody,native=false) {
  if (s.length>remaining*(native?2:1)) throw new RangeError('메모리 본문 크기 초과');
  let n=0;
  for (let i=0;i<s.length;i++) {
    const c=s.charCodeAt(i);
    if (c<128) {
      ++n;
      if (native && c===13 && s.charCodeAt(i+1)===10) ++i;
    } else if (c<2048) n+=2;
    else if (c>=0xd800 && c<=0xdbff && s.charCodeAt(i+1)>=0xdc00 && s.charCodeAt(i+1)<=0xdfff) {
      n+=4;
      ++i;
    } else n+=3;
    if (n>remaining) throw new RangeError('메모리 본문 크기 초과');
  }
  return n;
}
function bodyText(text,remaining) {
  bodyLength(text,remaining);
  return encode.encode(text);
}
function concatenate(pieces) {
  let length = 0;
  for (const piece of pieces) {
    length += piece.byteLength;
    bodyCapacity(length);
  }
  const data = new Uint8Array(length);
  let offset = 0;
  for (const piece of pieces) {
    data.set(piece,offset);
    offset += piece.byteLength;
  }
  return data;
}
function copyBuffer(value,remaining=maxMemoryBody) {
  let buffer=value,offset=0,length;
  if (ArrayBuffer.isView(value)) {
    const [backing,start,size]=viewKind(value)===undefined?dataAccess:arrayAccess;
    buffer=backing(value);
    offset=start(value);
    length=size(value);
  }
  if (resizable(buffer)) fail();
  const data=new NativeBytes(buffer,offset,length);
  bodyCapacity(data.byteLength,remaining);
  return new NativeBytes(data);
}
function mime(input) {
  if (input === undefined) return '';
  const type = string(input);
  bodyCapacity(type.length);
  return /[^\x20-\x7e]/.test(type) ? '' : type.toLowerCase();
}
function makeBlob(bytes,type) {
  const result = Object.create(Blob.prototype);
  blobs.set(result,{bytes:holdBytes(bytes),type});
  return result;
}
function offset(input, length) {
  const n = Math.trunc(+input) || 0;
  return n < 0 ? Math.max(length + n,0) : Math.min(n,length);
}
class Blob {
  constructor(parts = [], init = undefined) {
    if (!object(parts)) fail();
    const pieces = [];
    let remaining=maxMemoryBody;
    for (const part of parts) {
      bodyCapacity(pieces.length+1,maxBodyParts);
      const piece=blobs.has(part)?blob(part).bytes:
        ArrayBuffer.isView(part)||part instanceof ArrayBuffer?copyBuffer(part,remaining):string(part);
      // 옵션을 읽기 전에는 CRLF가 한 바이트로 줄어드는 경우를 허용한다.
      remaining-=typeof piece==='string'?bodyLength(piece,remaining,true):bodyCapacity(piece.byteLength,remaining);
      pieces.push(piece);
    }
    const opts = options(init);
    const endingOption = opts.endings;
    const endings = endingOption === undefined ? 'transparent' : string(endingOption);
    if (endings !== 'transparent' && endings !== 'native') fail();
    const type = mime(opts.type);
    remaining=maxMemoryBody;
    for(let i=0;i<pieces.length;i++) {
      const p=pieces[i];
      if (typeof p==='string') pieces[i]=bodyText(endings==='native'?p.replace(/\r\n?/g,'\n'):p,remaining);
      remaining-=bodyCapacity(pieces[i].byteLength,remaining);
    }
    const bytes=concatenate(pieces);
    blobs.set(this,{bytes:holdBytes(bytes),type});
  }
  get size() {return blob(this).bytes.byteLength;}
  get type() {return blob(this).type;}
  slice(start=0,end=undefined,type='') {
    const value = blob(this), length = value.bytes.length;
    const a = offset(start,length), b = end === undefined ? length : offset(end,length);
    return makeBlob(value.bytes.slice(a,Math.max(a,b)),mime(type));
  }
  stream() {return bytesStream(blob(this).bytes,null);}
  async text() {return new Decoder().decode(blob(this).bytes);}
  async bytes() {return blob(this).bytes.slice();}
  async arrayBuffer() {return blob(this).bytes.slice().buffer;}
}
class File extends Blob {
  constructor(parts,name,init=undefined) {
    if (arguments.length < 2 || parts === undefined) fail();
    super(parts,init);
    const modified = init?.lastModified;
    const time = modified === undefined ? Date.now() : +modified;
    const filename=usv(name);
    bodyLength(filename);
    files.set(this,{name:filename,time:Number.isFinite(time) ? Math.trunc(time) : 0});
  }
  get name() {return file(this).name;}
  get lastModified() {return file(this).time;}
  get webkitRelativePath() {file(this);return '';}
}
function entry(value,filename) {
  if (!blobs.has(value)) {
    if (filename !== undefined) fail();
    return usv(value);
  }
  if (files.has(value) && filename === undefined) return value;
  const original = files.get(value);
  const copy = Object.create(File.prototype);
  // 원본 바이트는 불변이며 읽기 API는 매번 복사본을 반환한다.
  blobs.set(copy,blob(value));
  files.set(copy,{name:filename === undefined ? 'blob' : usv(filename),
                  time:original?.time ?? Date.now()});
  return copy;
}
function* formEntries(state,index) {
  for (let i=0; i<state.list.length; i++) {
    const pair = state.list[i];
    yield index < 0 ? pair.slice(0,2) : pair[index];
  }
}
// set은 바뀔 항목과 중복 제거를 함께 계산한 뒤 한 번만 반영한다.
function putField(state,name,value,replace=false) {
  let size=bodyLength(name);
  if (typeof value==='string') size+=bodyLength(value);
  else {
    const data=blob(value);
    size+=data.bytes.byteLength+bodyLength(data.type)+bodyLength(file(value).name);
  }
  const row=[name,value,size];
  if (!replace) {
    bodyCapacity(state.list.length+1,maxBodyParts);
    holdBody(state,bodyCapacity(state.size+size));
    state.size+=size;
    state.list.push(row);
    return;
  }
  const list=[];
  let replaced=false,total=state.size+size;
  for(const current of state.list) {
    if(current[0]!==name) list.push(current);
    else {
      total-=current[2];
      if(!replaced) list.push(row);
      replaced=true;
    }
  }
  if(!replaced) list.push(row);
  bodyCapacity(list.length,maxBodyParts);
  holdBody(state,bodyCapacity(total));
  state.size=total;
  state.list=list;
}
class FormData {
  constructor(element=undefined) {
    if (element !== undefined) fail();
    forms.set(this,{list:[],size:0});
  }
  append(name,value,filename=undefined) {
    if (arguments.length < 2) fail();
    putField(form(this),usv(name),entry(value,filename));
  }
  set(name,value,filename=undefined) {
    if (arguments.length < 2) fail();
    putField(form(this),usv(name),entry(value,filename),true);
  }
  delete(name) {
    if (!arguments.length) fail();
    const state = form(this), key = usv(name);
    let total=state.size;
    const list=state.list.filter(([k,_,size])=>{
      if (k!==key) return true;
      total-=size;
      return false;
    });
    holdBody(state,total);
    state.size=total;
    state.list=list;
  }
  get(name) {
    if (!arguments.length) fail();
    const state = form(this), key = usv(name);
    return state.list.find(([k])=>k===key)?.[1] ?? null;
  }
  getAll(name) {
    if (!arguments.length) fail();
    const state = form(this), key = usv(name);
    return state.list.filter(([k])=>k===key).map(([,v])=>v);
  }
  has(name) {
    if (!arguments.length) fail();
    const state = form(this), key = usv(name);
    return state.list.some(([k])=>k===key);
  }
  entries() {return formEntries(form(this),-1);}
  keys() {return formEntries(form(this),0);}
  values() {return formEntries(form(this),1);}
  forEach(fn,receiver=undefined) {
    if (typeof fn !== 'function') fail();
    for (const [key,value] of formEntries(form(this),-1)) Reflect.apply(fn,receiver,[value,key,this]);
  }
}
Object.defineProperty(FormData.prototype,Symbol.iterator,
    {value:FormData.prototype.entries,writable:true,configurable:true});
function crlf(s) {return s.replace(/\r\n|\r|\n/g,'\r\n');}
function quoted(s) {return s.replace(/\r/g,'%0D').replace(/\n/g,'%0A').replace(/"/g,'%22');}
// 치환 후 한도를 넘는 입력은 큰 CRLF·퍼센트 문자열을 만들기 전에 거절한다.
function fieldText(s,available,normalize,escape) {
  let size=bodyLength(s,available);
  for (let i=0;i<s.length;i++) {
    const c=s.charCodeAt(i);
    if (c===13 || c===10) {
      if (normalize) {
        if (c===13 && s.charCodeAt(i+1)===10) ++i;
        else ++size;
        if (escape) size+=4;
      } else if (escape) size+=2;
    } else if (escape && c===34) size+=2;
    bodyCapacity(size,available);
  }
  const value=normalize?crlf(s):s;
  return escape?quoted(value):value;
}
function multipart(state) {
  if (!uuid) fail();
  const boundary = '----spinon-' + uuid();
  const parts=[];
  let remaining=maxMemoryBody;
  const add=piece=>{
    remaining-=bodyCapacity(piece.byteLength,remaining);
    parts.push(piece);
  };
  const line=s=>add(bodyText(s,remaining));
  for (const [name,value] of state.list) {
    const prefix = '--' + boundary + '\r\nContent-Disposition: form-data; name="' + fieldText(name,remaining,true,true) + '"';
    if (typeof value === 'string') {
      line(prefix + '\r\n\r\n' + fieldText(value,remaining,true,false) + '\r\n');
    } else {
      const data = blob(value);
      line(prefix + '; filename="' + fieldText(file(value).name,remaining,false,true) + '"\r\nContent-Type: ' +
        (data.type || 'application/octet-stream') + '\r\n\r\n');
      add(data.bytes);
      line('\r\n');
    }
  }
  line('--' + boundary + '--\r\n');
  return {bytes:concatenate(parts),type:'multipart/form-data; boundary=' + boundary};
}
)SPINONJS"
