namespace {
#if defined(__APPLE__) || defined(__ANDROID__)
void RandomBytes(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto view = args[0];
  if (!view->IsArrayBufferView()) return;
  CodecBytes bytes;
  if (!bytes.Get(view)) return;
  if (!(view->IsInt8Array() || view->IsUint8Array() || view->IsUint8ClampedArray() ||
        view->IsInt16Array() || view->IsUint16Array() || view->IsInt32Array() ||
        view->IsUint32Array() || view->IsBigInt64Array() || view->IsBigUint64Array())) {
    args.GetReturnValue().Set(17);
    return;
  }
  if (bytes.size > 65536) {
    args.GetReturnValue().Set(22);
    return;
  }
  if (bytes.size) arc4random_buf(bytes.data, bytes.size);
  args.GetReturnValue().Set(0);
}

void RandomUUID(const v8::FunctionCallbackInfo<v8::Value> &args) {
  uint8_t bytes[16];
  arc4random_buf(bytes, sizeof(bytes));
  bytes[6] = static_cast<uint8_t>((bytes[6] & 0x0f) | 0x40);
  bytes[8] = static_cast<uint8_t>((bytes[8] & 0x3f) | 0x80);
  constexpr char hex[] = "0123456789abcdef";
  char text[37]{};
  size_t pos = 0;
  for (size_t i = 0; i < sizeof(bytes); ++i) {
    if (i == 4 || i == 6 || i == 8 || i == 10) text[pos++] = '-';
    text[pos++] = hex[bytes[i] >> 4];
    text[pos++] = hex[bytes[i] & 15];
  }
  v8::Local<v8::String> result;
  if (v8::String::NewFromUtf8(args.GetIsolate(), text, v8::NewStringType::kNormal, 36)
          .ToLocal(&result)) args.GetReturnValue().Set(result);
}

bool InstallPlatformRandom(v8::Isolate *iso, v8::Local<v8::Context> context) {
  constexpr char kSource[] = R"SPINONJS((function(fill, uuid) {
    'use strict';
    const key = {}, Exception = DOMException, define = Object.defineProperty;
    class Crypto {
      #brand;
      constructor(secret = undefined) {
        if (secret !== key) throw new TypeError('Crypto를 직접 생성할 수 없습니다');
      }
      getRandomValues(array) {
        this.#brand;
        const code = fill(array);
        if (code === 0) return array;
        if (code === undefined) throw new TypeError('고정 길이 버퍼의 뷰가 필요합니다');
        const name = code === 17 ? 'TypeMismatchError' : 'QuotaExceededError';
        const error = new Exception(name,name);
        define(error,'code',{value:code,configurable:true});
        throw error;
      }
      randomUUID() { this.#brand; return uuid(); }
    }
    define(Crypto.prototype,Symbol.toStringTag,{value:'Crypto',configurable:true});
    for (const name of ['getRandomValues','randomUUID'])
      define(Crypto.prototype,name,{enumerable:true});
    const crypto = new Crypto(key);
    define(globalThis,'Crypto',{value:Crypto,configurable:true,writable:true});
    define(globalThis,'crypto',{get:()=>crypto,configurable:true,enumerable:true});
  }))SPINONJS";
  v8::TryCatch caught(iso);
  v8::Local<v8::Script> script;
  v8::Local<v8::Value> setup;
  v8::Local<v8::Function> fill, uuid;
  if (!v8::Script::Compile(context, v8::String::NewFromUtf8Literal(iso, kSource)).ToLocal(&script) ||
      !script->Run(context).ToLocal(&setup) || !setup->IsFunction() ||
      !v8::Function::New(context, RandomBytes).ToLocal(&fill) ||
      !v8::Function::New(context, RandomUUID).ToLocal(&uuid)) return false;
  v8::Local<v8::Value> args[] = {fill,uuid};
  return !setup.As<v8::Function>()->Call(context,context->Global(),2,args).IsEmpty();
}
#else
// 지원 대상이 아닌 호스트에 대체 난수원을 설치하지 않는다.
bool InstallPlatformRandom(v8::Isolate *, v8::Local<v8::Context>) { return true; }
#endif
}  // namespace
