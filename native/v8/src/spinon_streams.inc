R"SPINONJS(
const streams = new WeakMap(), readers = new WeakMap(), controls = new WeakMap();
const streamState = value => streams.get(value) || fail();
const controlState = value => controls.get(value) || fail();
const readerState = value => readers.get(value) || fail();
const internal = {};
function pendingRead() {
  let resolve, reject;
  const promise = new Promise((yes,no) => {resolve=yes;reject=no;});
  return {promise,resolve,reject};
}
function closedRead() {
  const record = pendingRead();
  record.promise.catch(() => {});
  return record;
}
function desired(state) {
  if (state.phase === 'failed') return null;
  if (state.phase === 'closed') return 0;
  return state.limit - state.queue.length;
}
function complete(state, failed, cause) {
  if (state.phase !== 'open') return;
  state.phase = failed ? 'failed' : 'closed';
  state.failure = cause;
  state.queue.length = 0;
  if (state.memory) state.memory.bytes = null;
  state.pull = state.cancel = state.source = state.disturb = null;
  const reader = state.reader;
  if (!reader) return;
  if (failed) reader.end.reject(cause);
  else reader.end.resolve();
  for (const read of state.pending.splice(0)) {
    if (failed) read.reject(cause);
    else read.resolve({value:undefined,done:true});
  }
}
function pullIfNeeded(state) {
  if (!state.started || state.phase !== 'open' || state.closing || !state.pull ||
      (!state.pending.length && desired(state) <= 0)) return;
  if (state.pulling) {
    state.again = true;
    return;
  }
  state.pulling = true;
  let result;
  try {
    result = Reflect.apply(state.pull,state.source,[state.control]);
  } catch (error) {
    complete(state,true,error);
    return;
  }
  Promise.resolve(result).then(() => {
    state.pulling = false;
    if (state.again) {
      state.again = false;
      pullIfNeeded(state);
    }
  }, error=>complete(state,true,error));
}
function disturb(state) {
  state.disturbed = true;
  if (state.disturb) {
    state.disturb();
    state.disturb = null;
  }
}
async function cancelStream(state, reason) {
  disturb(state);
  if (state.phase === 'closed') return;
  if (state.phase === 'failed') throw state.failure;
  const cancel = state.cancel, source = state.source;
  complete(state,false);
  if (cancel) await Reflect.apply(cancel,source,[reason]);
}
class ReadableStreamDefaultController {
  constructor(key = undefined) { if (key !== internal) fail(); }
  get desiredSize() { return desired(controlState(this)); }
  enqueue(value = undefined) {
    const state = controlState(this);
    if (state.phase !== 'open' || state.closing) fail();
    if (state.live) return pushLive(state,value);
    const read = state.pending.shift();
    if (read) read.resolve({value,done:false});
    else state.queue.push(value);
    pullIfNeeded(state);
  }
  close() {
    const state = controlState(this);
    if (state.phase !== 'open' || state.closing) fail();
    state.closing = true;
    if (state.live) return drainLive(state);
    if (!state.queue.length) complete(state,false);
  }
  error(error = undefined) {complete(controlState(this),true,error);}
}
function acquireReader(stream, byob) {
  const state = streamState(stream);
  if (state.reader || (byob && !state.memory && !state.live)) fail();
  const reader = {state,end:closedRead()};
  state.reader = reader;
  if (state.phase === 'closed') reader.end.resolve();
  if (state.phase === 'failed') reader.end.reject(state.failure);
  return reader;
}
function releaseReader(reader) {
  const state = reader.state;
  if (!state) return;
  const error = new TypeError('독자 잠금을 해제했습니다');
  if (state.phase !== 'open') reader.end = closedRead();
  reader.end.reject(error);
  reader.state = state.reader = null;
  for (const read of state.pending.splice(0)) read.reject(error);
}
class ReadableStreamDefaultReader {
  constructor(stream) {
    readers.set(this,acquireReader(stream,false));
  }
  get closed() { return readers.get(this)?.end.promise ?? Promise.reject(new TypeError()); }
  async cancel(reason=undefined) {
    const state = readerState(this).state;
    if (!state) fail();
    await cancelStream(state,reason);
  }
  read() {
    const state = readers.get(this)?.state;
    if (!state) return Promise.reject(new TypeError('독자 잠금이 없습니다'));
    disturb(state);
    if (state.phase === 'failed') return Promise.reject(state.failure);
    if (state.live) return readLive(state,{});
    if (state.phase === 'closed') return Promise.resolve({value:undefined,done:true});
    const read = pendingRead();
    if (state.queue.length) {
      const value = state.queue.shift();
      if (state.queuedBytes !== undefined) state.queuedBytes -= value.byteLength;
      if (state.closing && !state.queue.length) complete(state,false);
      read.resolve({value,done:false});
    } else state.pending.push(read);
    pullIfNeeded(state);
    return read.promise;
  }
  releaseLock() {
    releaseReader(readerState(this));
  }
}
class ReadableStream {
  constructor(source={},strategy={}) {
    if (!object(source)) fail();
    const opts = options(strategy);
    if (source.type !== undefined || opts.size !== undefined) fail();
    const highWaterMark = opts.highWaterMark;
    const limit = highWaterMark === undefined ? 1 : +highWaterMark;
    if (Number.isNaN(limit) || limit < 0) throw new RangeError('잘못된 대기열 상한입니다');
    const {start,pull,cancel} = source;
    for (const op of [start,pull,cancel]) if (op !== undefined && typeof op !== 'function') fail();
    const control = new ReadableStreamDefaultController(internal);
    const state = {source,pull,cancel,limit,control,queue:[],pending:[],reader:null,memory:null,
                   phase:'open',started:false,pulling:false,again:false,closing:false};
    streams.set(this,state);
    controls.set(control,state);
    const result = start && Reflect.apply(start,source,[control]);
    Promise.resolve(result).then(() => {
      state.started = true;
      pullIfNeeded(state);
    },error=>complete(state,true,error));
  }
  get locked() {return !!streamState(this).reader;}
  values(opts = undefined) {
    const preserve = !!options(opts).preventCancel;
    const reader = new ReadableStreamDefaultReader(this);
    let finished = false, chain = Promise.resolve();
    const serial = operation => {
      const result = chain.then(operation);
      chain = result.then(()=>{},()=>{});
      return result;
    };
    return {
      [Symbol.asyncIterator]() {return this;},
      next() {
        return serial(async () => {
          if (finished) return {done:true,value:undefined};
          try {
            const result = await reader.read();
            if (!result.done) return result;
            finished = true;
            return result;
          } catch (error) {
            finished = true;
            throw error;
          } finally {
            if (finished) reader.releaseLock();
          }
        });
      },
      return(value) {
        return serial(async () => {
          if (!finished) {
            finished = true;
            const pending = preserve ? undefined : reader.cancel(value);
            reader.releaseLock();
            await pending;
          }
          return {done:true,value};
        });
      }
    };
  }
  getReader(opts = undefined) {
    const mode = options(opts).mode;
    if (mode !== undefined) {
      if (string(mode) !== 'byob') fail();
      return new ReadableStreamBYOBReader(this);
    }
    return new ReadableStreamDefaultReader(this);
  }
  async cancel(reason=undefined) {
    const state = streamState(this);
    if (state.reader) fail();
    await cancelStream(state,reason);
  }
}
Object.defineProperty(ReadableStream.prototype,Symbol.asyncIterator,
    {value:ReadableStream.prototype.values,writable:true,configurable:true});
// 원본과 분리한 바이트만 독자에게 넘긴다. 요청이 없을 때는 청크를 복사하지 않는다.
function bytesStream(bytes,owner) {
  const memory = {bytes,offset:0};
  const stream = new ReadableStream({pull(control) {
    const {bytes,offset} = memory;
    if (offset < bytes.length) {
      const end = Math.min(bytes.length,offset+65536);
      memory.offset = end;
      control.enqueue(bytes.slice(offset,end));
    }
    if (memory.offset === bytes.length) control.close();
  }},{highWaterMark:0});
  streamState(stream).memory = memory;
  if (owner) streamState(stream).disturb = () => {
    owner.used = true;
    owner.bytes = null;
  };
  return stream;
}
function bodyStream(state) {
  if (!state.stream && state.bytes !== null) state.stream = bytesStream(state.bytes,state);
  return state.stream ?? null;
}
function bodyUsed(state) {
  return state.used || !!(state.stream && streamState(state.stream).disturbed);
}
function checkAvailable(state) {
  if (bodyUsed(state) || (state.stream && streamState(state.stream).reader)) fail();
}
function takeBody(state) {
  const stream = bodyStream(state);
  if (!stream) return;
  const data = streamState(stream);
  new ReadableStreamDefaultReader(stream);
  complete(data,false);
}
)SPINONJS"
