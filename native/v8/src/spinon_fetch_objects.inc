R"SPINONJS(
const requests = new WeakMap(), responses = new WeakMap();
const request = target => requests.get(target) || fail();
const response = target => responses.get(target) || fail();
const encode = new TextEncoder(), Decoder = TextDecoder;
const address = URL, Query = URLSearchParams, Signal = AbortSignal, Controller = AbortController;
const parseJson = JSON.parse, writeJson = JSON.stringify;
function extract(value) {
  if (value == null) return {bytes:null,type:null};
  if (streams.has(value)) fail();
  if (blobs.has(value)) {
    const data = blob(value);
    return {bytes:data.bytes.slice(),type:data.type};
  }
  if (forms.has(value)) return multipart(form(value));
  if (ArrayBuffer.isView(value) || value instanceof ArrayBuffer) return {bytes:copyBuffer(value),type:null};
  if (value instanceof Query)
    return {bytes:bodyText(Query.prototype.toString.call(value)),
            type:'application/x-www-form-urlencoded;charset=UTF-8'};
  return {bytes:bodyText(string(value)),type:'text/plain;charset=UTF-8'};
}
function installBody(state, body) {
  state.bytes = holdBytes(body.bytes);
  state.used = false;
  if (body.type && !fields(state.headers).map.has('content-type'))
    insert(state.headers,'content-type',body.type,false);
}
function consume(state) {
  checkAvailable(state);
  if (state.bytes === null) return new Uint8Array();
  takeBody(state);
  state.used = true;
  const bytes = state.bytes;
  state.bytes = null;
  return bytes;
}
function addBody(proto, check) {
  const methods = {
    get body() {return bodyStream(check(this));},
    get bodyUsed() {return bodyUsed(check(this));},
    async text() {
      const state = check(this);
      return new Decoder().decode(state.producer ? await collectBody(state) : consume(state));
    },
    async json() {
      const state = check(this);
      return parseJson(new Decoder().decode(state.producer ? await collectBody(state) : consume(state)));
    },
    async bytes() {
      const state = check(this);
      return state.producer ? collectBody(state) : consume(state);
    },
    async blob() {
      const state = check(this);
      const type = fields(state.headers).map.get('content-type')?.join(', ') ?? '';
      return makeBlob(state.producer ? await collectBody(state) : consume(state),mime(type));
    },
    async formData() {
      const state = check(this);
      const type = fields(state.headers).map.get('content-type')?.[0] ?? '';
      const essence = type.split(';')[0].trim().toLowerCase();
      const boundary = essence === 'multipart/form-data' ? multipartBoundary(type) : null;
      const bytes = state.producer ? await collectBody(state) : consume(state);
      if (boundary) return readMultipart(bytes,boundary);
      if (essence !== 'application/x-www-form-urlencoded') fail();
      const formData = new FormData();
      let count=0,first=true;
      for(const byte of bytes) {
        if (byte===38) first=true;
        else if (first) {
          bodyCapacity(++count,maxBodyParts);
          first=false;
        }
      }
      const query = new Query('?' + new Decoder('utf-8',{ignoreBOM:true}).decode(bytes));
      for (const [name,value] of query) putField(form(formData),name,value);
      return formData;
    },
    async arrayBuffer() {
      const state = check(this);
      return (state.producer ? await collectBody(state) : consume(state)).buffer;
    }
  };
  Object.defineProperties(proto,Object.getOwnPropertyDescriptors(methods));
}
// 앱이 교체한 반복자나 메서드를 부르지 않고 헤더와 변경 권한을 함께 복제한다.
function copyHeaders(source) {
  const headers = new Headers();
  const input = fields(source), output = fields(headers);
  output.guard = input.guard;
  for (const [name, values] of input.map) output.map.set(name,values.slice());
  return headers;
}
function cloneState(state) {
  checkAvailable(state);
  const headers = copyHeaders(state.headers);
  if (state.producer) {
    const [left,right] = splitBody(state.stream);
    state.stream = left;
    return {...state,headers,stream:right};
  }
  const bytes = holdBytes(state.bytes?.slice() ?? null);
  if (state.stream) {
    takeBody(state);
    state.stream = null;
  }
  return {...state,headers,bytes};
}
function options(value) {
  if (value != null && !object(value)) fail();
  return value ?? {};
}
// 복제와 달리 하나의 새 본문으로 이전한다. 원본은 즉시 잠그고 사용 표시한다.
function moveBody(source) {
  const reader = new ReadableStreamDefaultReader(source);
  disturb(streamState(source));
  return new ReadableStream({
    async pull(control) {
      const {done,value} = await readDefault(reader);
      if (done) control.close();
      else control.enqueue(value);
    },
    cancel(reason) { return cancelStream(streamState(source),reason); },
  },{highWaterMark:0});
}
class Request {
  constructor(input, init = undefined) {
    if (!arguments.length) fail();
    const opts = options(init);
    const original = requests.get(input);
    const url = new address(original ? original.url : string(input));
    if (url.username || url.password) fail();
    const supplied = opts.method;
    let method = supplied === undefined ? original?.method ?? 'GET' : token(supplied);
    if (unsafeMethod(method)) fail();
    if (/^(delete|get|head|options|post|put)$/i.test(method)) method = method.toUpperCase();
    const initialHeaders = opts.headers;
    const headers = initialHeaders === undefined && original
      ? copyHeaders(original.headers) : fill(new Headers(),initialHeaders,'request');
    const cancellation = opts.signal;
    const source = cancellation === undefined ? original?.signal : cancellation;
    const signal = source == null ? new Controller().signal : Signal.any([source]);
    const state = {url:url.href,method,headers,signal};
    const value = opts.body;
    const duplex = opts.duplex;
    if (duplex !== undefined && string(duplex) !== 'half') fail();
    const transfer = value == null && original;
    const producer = transfer ? original.producer : streams.has(value);
    if (producer) {
      if (method !== 'POST' || (!transfer && duplex === undefined) ||
          opts.keepalive || opts.mode === 'no-cors') fail();
      state.stream = transfer ? original.stream : value;
      checkAvailable(state);
      if (transfer) state.stream = moveBody(state.stream);
      state.producer = true;
      installBody(state,{bytes:null,type:null});
      requests.set(this,state);
      return;
    }
    if (transfer) checkAvailable(original);
    const body = transfer ? {bytes:original.bytes,type:null} : extract(value);
    if (body.bytes !== null && (method === 'GET' || method === 'HEAD')) fail();
    installBody(state,body);
    // 모든 검사가 끝난 뒤에만 원본에서 본문을 이동한다.
    if (transfer && body.bytes !== null) consume(original);
    requests.set(this,state);
  }
  get duplex() {request(this); return 'half';}
  get url() {return request(this).url;}
  get method() {return request(this).method;}
  get headers() {return request(this).headers;}
  get signal() {return request(this).signal;}
  clone() {
    const state = cloneState(request(this));
    state.signal = Signal.any([state.signal]);
    const result = Object.create(Request.prototype);
    requests.set(result,state);
    return result;
  }
}
function unsignedShort(value) {
  return (+value >>> 0) & 65535;
}
function makeResponse(state) {
  const result = Object.create(Response.prototype);
  responses.set(result,state);
  return result;
}
function immutable(type, status, location) {
  const headers = new Headers();
  if (location) insert(headers,'location',location,false);
  fields(headers).guard = 'immutable';
  return makeResponse({type,status,statusText:'',headers,bytes:null,used:false});
}
class Response {
  constructor(body = null, init = undefined) {
    const producer = streams.has(body);
    const data = producer ? {bytes:null,type:null} : extract(body);
    const opts = options(init);
    const code = opts.status, description = opts.statusText;
    const status = code === undefined ? 200 : unsignedShort(code);
    const statusText = description === undefined ? '' : byteString(description);
    if (status < 200 || status > 599) throw new RangeError('응답 상태 범위 초과');
    if (/[^\t\x20-\x7e\x80-\xff]/.test(statusText)) fail();
    if ((producer || data.bytes !== null) && [204,205,304].includes(status)) fail();
    const headers = fill(new Headers(),opts.headers,'response');
    const state = {type:'default',status,statusText,headers,producer};
    if (producer) {
      state.stream = body;
      checkAvailable(state);
    }
    installBody(state,data);
    responses.set(this,state);
  }
  get type() {return response(this).type;}
  get status() {return response(this).status;}
  get statusText() {return response(this).statusText;}
  get ok() {const status = response(this).status; return status >= 200 && status < 300;}
  get url() {return response(this).url ?? '';}
  get redirected() {response(this); return false;}
  get headers() {return response(this).headers;}
  clone() {return makeResponse(cloneState(response(this)));}
  static error() {return immutable('error',0);}
  static redirect(input, status = 302) {
    const location = new address(string(input)).href;
    const code = unsignedShort(status);
    if (![301,302,303,307,308].includes(code)) throw new RangeError('리다이렉트 상태 오류');
    return immutable('default',code,location);
  }
  static json(value, init = undefined) {
    const body = writeJson(value);
    if (body === undefined) fail();
    const result = new Response(bodyText(body),init);
    const headers = response(result).headers;
    if (!fields(headers).map.has('content-type')) insert(headers,'content-type','application/json',false);
    return result;
  }
}
addBody(Request.prototype,request);
addBody(Response.prototype,response);
for (const ctor of [ReadableStream,ReadableStreamDefaultReader,ReadableStreamBYOBReader,ReadableStreamDefaultController,
                    Blob,File,FormData,Headers,Request,Response]) {
  const proto = ctor.prototype;
  for (const key of Object.getOwnPropertyNames(proto)) {
    if (key !== 'constructor') Object.defineProperty(proto,key,{enumerable:true});
  }
  Object.defineProperty(proto,Symbol.toStringTag,{value:ctor.name, configurable:true});
  Object.defineProperty(globalThis,ctor.name,{value:ctor,writable:true,configurable:true});
}
)SPINONJS"
