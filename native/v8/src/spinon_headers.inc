R"SPINONJS(
const fail = () => {throw new TypeError('요청 또는 응답의 입력이나 상태가 올바르지 않습니다');};
const object = x => x !== null && (typeof x === 'object' || typeof x === 'function');
const string = x => typeof x === 'symbol' ? fail() : String(x);
function byteString(value) {
  const s = string(value);
  if (/[^\x00-\xff]/.test(s)) fail();
  return s;
}
function token(value) {
  const name = byteString(value);
  if (!/^[!#$%&'*+.^_\x60|~0-9a-zA-Z-]+$/.test(name)) fail();
  return name;
}
function normalize(value) {
  const text = byteString(value).replace(/^[\t\r\n ]+|[\t\r\n ]+$/g,'');
  if (/[\0\r\n]/.test(text)) fail();
  return text;
}
const forbidden = new Set([
  'accept-charset','accept-encoding','access-control-request-headers','access-control-request-method',
  'connection','content-length','cookie','cookie2','date','dnt','expect','host','keep-alive',
  'origin','referer','set-cookie','te','trailer','transfer-encoding','upgrade','via'
]);
const unsafeMethod = method => /^(connect|trace|track)$/i.test(method);
function allowed(state, name, value) {
  if (state.guard === 'immutable') fail();
  if (state.guard === 'response') return name !== 'set-cookie' && name !== 'set-cookie2';
  if (state.guard !== 'request') return true;
  if (forbidden.has(name) || /^(proxy-|sec-)/.test(name)) return false;
  if (/^(x-http-method|x-http-method-override|x-method-override)$/.test(name))
    return !value.split(',').some(part => unsafeMethod(part.trim()));
  return true;
}
const headerStates = new WeakMap();
const fields = headers => headerStates.get(headers) || fail();
function insert(headers, key, value, replace) {
  const state = fields(headers);
  const name = token(key).toLowerCase();
  const text = normalize(value);
  if (!allowed(state,name,text)) return;
  state.cache = null;
  const previous = state.map.get(name);
  if (replace || !previous) state.map.set(name,[text]);
  else previous.push(text);
}
function fill(headers, init, guard) {
  const state = fields(headers);
  state.guard = guard;
  if (init === undefined) return headers;
  if (!object(init)) fail();
  const method = init[Symbol.iterator];
  if (method != null) {
    for (const row of {[Symbol.iterator]:() => Reflect.apply(method,init,[])}) {
      if (!object(row)) fail();
      const pair = [];
      for (const x of row) pair.push(byteString(x));
      if (pair.length !== 2) fail();
      insert(headers,pair[0],pair[1],false);
    }
  } else {
    for (const key of Reflect.ownKeys(init)) {
      if (Object.prototype.propertyIsEnumerable.call(init,key))
        insert(headers,key,init[key],false);
    }
  }
  return headers;
}
function sorted(state) {
  if (state.cache) return state.cache;
  const out = [];
  for (const name of [...state.map.keys()].sort()) {
    const values = state.map.get(name);
    if (name === 'set-cookie') {
      for (const value of values) out.push([name,value]);
    } else out.push([name,values.join(', ')]);
  }
  state.cache = out;
  return out;
}
function* sequence(state, index) {
  for (let i=0; ; ++i) {
    const pair = sorted(state)[i];
    if (!pair) return;
    yield index < 0 ? pair.slice() : pair[index];
  }
}
class Headers {
  constructor(init = undefined) {
    headerStates.set(this,{map:new Map(), guard:'none'});
    fill(this,init,'none');
  }
  append(name,value) {
    if (arguments.length < 2) fail();
    insert(this,name,value,false);
  }
  set(name,value) {
    if (arguments.length < 2) fail();
    insert(this,name,value,true);
  }
  delete(name) {
    if (!arguments.length) fail();
    const state = fields(this), key = token(name).toLowerCase();
    if (allowed(state,key,'') && state.map.delete(key)) state.cache = null;
  }
  get(name) {
    if (!arguments.length) fail();
    return fields(this).map.get(token(name).toLowerCase())?.join(', ') ?? null;
  }
  has(name) {
    if (!arguments.length) fail();
    return fields(this).map.has(token(name).toLowerCase());
  }
  getSetCookie() { return fields(this).map.get('set-cookie')?.slice() ?? []; }
  entries() { return sequence(fields(this),-1); }
  keys() { return sequence(fields(this),0); }
  values() { return sequence(fields(this),1); }
  forEach(fn, receiver = undefined) {
    const state = fields(this);
    if (typeof fn !== 'function') fail();
    for (const [k,v] of sequence(state,-1)) Reflect.apply(fn,receiver,[v,k,this]);
  }
}
Object.defineProperty(Headers.prototype,Symbol.iterator,
    {value:Headers.prototype.entries, writable:true, configurable:true});
)SPINONJS"
