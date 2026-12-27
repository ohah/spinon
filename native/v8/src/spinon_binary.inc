R"SPINONJS(
const blobs = new WeakMap(), files = new WeakMap(), forms = new WeakMap();
const blob = target => blobs.get(target) || fail();
const file = target => files.get(target) || fail();
const form = target => forms.get(target) || fail();
const uuid = globalThis.crypto?.randomUUID.bind(globalThis.crypto);
const wellFormed = Function.call.bind(String.prototype.toWellFormed);
const usv = value => wellFormed(string(value));
function concatenate(pieces) {
  let length = 0;
  for (const piece of pieces) {
    length += piece.byteLength;
    if (!Number.isSafeInteger(length)) throw new RangeError('본문 길이 초과');
  }
  const data = new Uint8Array(length);
  let offset = 0;
  for (const piece of pieces) {
    data.set(piece,offset);
    offset += piece.byteLength;
  }
  return data;
}
function copyBuffer(value) {
  const view = ArrayBuffer.isView(value);
  const buffer = view ? value.buffer : value;
  if (!(buffer instanceof ArrayBuffer) || buffer.resizable) fail();
  const data = view ? new Uint8Array(buffer,value.byteOffset,value.byteLength) : new Uint8Array(buffer);
  return data.slice();
}
function mime(input) {
  if (input === undefined) return '';
  const type = string(input);
  return /[^\x20-\x7e]/.test(type) ? '' : type.toLowerCase();
}
function makeBlob(bytes,type) {
  const result = Object.create(Blob.prototype);
  blobs.set(result,{bytes,type});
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
    for (const part of parts) {
      if (blobs.has(part)) pieces.push(blob(part).bytes);
      else if (ArrayBuffer.isView(part) || part instanceof ArrayBuffer) pieces.push(copyBuffer(part));
      else pieces.push(string(part));
    }
    const opts = options(init);
    const endingOption = opts.endings;
    const endings = endingOption === undefined ? 'transparent' : string(endingOption);
    if (endings !== 'transparent' && endings !== 'native') fail();
    const type = mime(opts.type);
    const bytes = concatenate(pieces.map(p => typeof p === 'string'
      ? encode.encode(endings === 'native' ? p.replace(/\r\n?/g,'\n') : p) : p));
    blobs.set(this,{bytes,type});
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
    files.set(this,{name:usv(name),time:Number.isFinite(time) ? Math.trunc(time) : 0});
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
    yield index < 0 ? pair.slice() : pair[index];
  }
}
class FormData {
  constructor(element=undefined) {
    if (element !== undefined) fail();
    forms.set(this,{list:[]});
  }
  append(name,value,filename=undefined) {
    if (arguments.length < 2) fail();
    const state = form(this), pair = [usv(name),entry(value,filename)];
    state.list.push(pair);
  }
  set(name,value,filename=undefined) {
    if (arguments.length < 2) fail();
    const state = form(this), pair = [usv(name),entry(value,filename)];
    let replaced = false;
    state.list = state.list.filter(row => {
      if (row[0] !== pair[0]) return true;
      if (replaced) return false;
      row[1] = pair[1];
      replaced = true;
      return true;
    });
    if (!replaced) state.list.push(pair);
  }
  delete(name) {
    if (!arguments.length) fail();
    const state = form(this), key = usv(name);
    state.list = state.list.filter(([k]) => k !== key);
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
function multipart(state) {
  if (!uuid) fail();
  const boundary = '----spinon-' + uuid();
  const parts = [], line = s => parts.push(encode.encode(s));
  for (const [name,value] of state.list) {
    const prefix = '--' + boundary + '\r\nContent-Disposition: form-data; name="' + quoted(crlf(name)) + '"';
    if (typeof value === 'string') {
      line(prefix + '\r\n\r\n' + crlf(value) + '\r\n');
    } else {
      const data = blob(value);
      line(prefix + '; filename="' + quoted(file(value).name) + '"\r\nContent-Type: ' +
        (data.type || 'application/octet-stream') + '\r\n\r\n');
      parts.push(data.bytes);
      line('\r\n');
    }
  }
  line('--' + boundary + '--\r\n');
  return {bytes:concatenate(parts),type:'multipart/form-data; boundary=' + boundary};
}
)SPINONJS"
