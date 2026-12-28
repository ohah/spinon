R"SPINONJS(
// 기본 독자와 같은 커서를 사용하되 잠금의 종류를 구분한다.
const byteReaders = new WeakMap();
const typedArray = Object.getPrototypeOf(Uint8Array.prototype);
const intrinsicGet = (proto,key) => Function.call.bind(Object.getOwnPropertyDescriptor(proto,key).get);
const viewKind = intrinsicGet(typedArray,Symbol.toStringTag);
const viewAccess = proto => ['buffer','byteOffset','byteLength'].map(key=>intrinsicGet(proto,key));
const arrayAccess = viewAccess(typedArray), dataAccess = viewAccess(DataView.prototype);
const resizable = intrinsicGet(ArrayBuffer.prototype,'resizable');
const transfer = Function.call.bind(ArrayBuffer.prototype.transfer);
const setBytes = Function.call.bind(Uint8Array.prototype.set);
const NativeBytes = Uint8Array, NativeDataView = DataView;
const arrayKinds = new Map([Int8Array,Uint8Array,Uint8ClampedArray,Int16Array,Uint16Array,
  Int32Array,Uint32Array,Float32Array,Float64Array,BigInt64Array,BigUint64Array,
  ...(typeof Float16Array === 'function' ? [Float16Array] : [])
].map(ctor=>[ctor.name,ctor]));

class ReadableStreamBYOBReader {
  constructor(stream) {
    byteReaders.set(this,acquireReader(stream,true));
  }
  get closed() {return byteReaders.get(this)?.end.promise ?? Promise.reject(new TypeError());}
  async cancel(reason=undefined) {
    const state = byteReaders.get(this)?.state;
    if (!state) fail();
    await cancelStream(state,reason);
  }
  releaseLock() {releaseReader(byteReaders.get(this) || fail());}
  async read(view, opts=undefined) {
    const option = options(opts).min;
    const min = option === undefined ? 1 : Math.trunc(+option);
    if (!Number.isSafeInteger(min) || min < 1 || !ArrayBuffer.isView(view)) fail();
    const kind = viewKind(view);
    const ctor = kind === undefined ? NativeDataView : arrayKinds.get(kind);
    if (!ctor) fail();
    const width = kind === undefined ? 1 : ctor.BYTES_PER_ELEMENT;
    const [bufferOf,offsetOf,lengthOf] = kind === undefined ? dataAccess : arrayAccess;
    const buffer = bufferOf(view), start = offsetOf(view), size = lengthOf(view);
    if (!size || resizable(buffer)) fail();
    if (min > size/width) throw new RangeError('최소 읽기 수가 뷰의 크기를 넘습니다');
    const state = byteReaders.get(this)?.state;
    if (!state) fail();
    disturb(state);
    if (state.phase === 'failed') throw state.failure;
    // 호출자가 가진 별칭은 모두 분리한다. 뷰 밖의 바이트와 원래 시작 위치를 보존한다.
    const target = transfer(buffer);
    if (state.live) return readLive(state,{view:ctor,target,start,size,min,width});
    const memory = state.memory;
    const left = memory.bytes ? memory.bytes.length - memory.offset : 0;
    const count = Math.min(size,left);
    const length = count - count % width;
    if (length < min * width && count !== length) {
      const error = new TypeError('마지막 바이트가 뷰의 원소 크기에 맞지 않습니다');
      complete(state,true,error);
      throw error;
    }
    if (length) {
      const data = memory.bytes;
      const piece = new NativeBytes(arrayAccess[0](data),arrayAccess[1](data)+memory.offset,length);
      setBytes(new NativeBytes(target,start,length),piece);
      memory.offset += length;
    }
    if (length === left) complete(state,false);
    return {value:new ctor(target,start,length/width),done:length<min*width};
  }
}
)SPINONJS"
