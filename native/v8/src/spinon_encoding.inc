SpinonDecoder::~SpinonDecoder() {
  if (state) owner->decoder_host.close(state);
}

namespace {
struct CodecOutput {
  v8::Isolate *isolate;
  v8::Local<v8::String> text;
};

int32_t WriteCodecString(void *user, const uint8_t *source, size_t length) {
  auto *out = static_cast<CodecOutput *>(user);
  if (length > v8::String::kMaxLength) return 2;
  if (!length) {
    out->text = v8::String::Empty(out->isolate);
    return 0;
  }
  return v8::String::NewFromUtf8(out->isolate, reinterpret_cast<const char *>(source),
      v8::NewStringType::kNormal, static_cast<int>(length)).ToLocal(&out->text) ? 0 : 2;
}

void CodecError(v8::Isolate *isolate, bool range = false) {
  isolate->ThrowException(range
      ? v8::Exception::RangeError(v8::String::NewFromUtf8Literal(isolate, "인코딩 이름 또는 길이 오류"))
      : v8::Exception::TypeError(v8::String::NewFromUtf8Literal(isolate, "문자 변환 입력 오류")));
}

// 공유·가변 버퍼를 제외한다. 오프셋을 적용하고 동기 변환이 끝날 때까지 저장소를 유지한다.
struct CodecBytes {
  std::shared_ptr<v8::BackingStore> store;
  uint8_t *data = nullptr;
  size_t size = 0;
  bool Get(v8::Local<v8::Value> input) {
    v8::Local<v8::ArrayBuffer> buffer;
    size_t offset = 0;
    if (input->IsArrayBufferView()) {
      auto view = input.As<v8::ArrayBufferView>();
      buffer = view->Buffer();
      offset = view->ByteOffset();
      size = view->ByteLength();
    } else if (input->IsArrayBuffer()) {
      buffer = input.As<v8::ArrayBuffer>();
      size = buffer->ByteLength();
    } else {
      return false;
    }
    if (buffer->IsSharedArrayBuffer() || buffer->IsResizableByUserJavaScript()) return false;
    if (!size) return true;
    store = buffer->GetBackingStore();
    if (offset > store->ByteLength() || size > store->ByteLength() - offset) return false;
    data = static_cast<uint8_t *>(store->Data()) + offset;
    return true;
  }
};

void EncodeUtf8(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *iso = args.GetIsolate();
  if (!args[0]->IsString()) return CodecError(iso);
  auto source = args[0].As<v8::String>();
  const bool create = args[1]->IsUndefined();
  v8::Local<v8::Uint8Array> dest;
  if (create) {
    const size_t length = source->Utf8Length(iso);
    v8::Local<v8::ArrayBuffer> buffer;
    if (!v8::ArrayBuffer::MaybeNew(iso, length).ToLocal(&buffer)) return CodecError(iso, true);
    dest = v8::Uint8Array::New(buffer, 0, length);
  } else {
    if (!args[1]->IsUint8Array()) return CodecError(iso);
    dest = args[1].As<v8::Uint8Array>();
  }
  CodecBytes bytes;
  if (!bytes.Get(dest)) return CodecError(iso);
  size_t read = 0, written = 0;
  if (bytes.size) {
    written = source->WriteUtf8(iso, reinterpret_cast<char *>(bytes.data), bytes.size,
        v8::String::WriteFlags::kReplaceInvalidUtf8, &read);
  }
  if (create) {
    if (written != bytes.size) return CodecError(iso, true);
    args.GetReturnValue().Set(dest);
    return;
  }
  auto result = v8::Object::New(iso);
  auto context = iso->GetCurrentContext();
  if (result->CreateDataProperty(context, v8::String::NewFromUtf8Literal(iso, "read"),
          v8::Number::New(iso, read)).FromMaybe(false) &&
      result->CreateDataProperty(context, v8::String::NewFromUtf8Literal(iso, "written"),
          v8::Number::New(iso, written)).FromMaybe(false))
    args.GetReturnValue().Set(result);
}

void ReleaseDecoder(const v8::WeakCallbackInfo<SpinonDecoder> &info) {
  auto *decoder = info.GetParameter();
  decoder->handle.Reset();
  decoder->owner->decoders.erase(decoder);
}

void DecodeText(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *iso = args.GetIsolate();
  auto *decoder = static_cast<SpinonDecoder *>(
      args.Data().As<v8::External>()->Value(v8::kExternalPointerTypeTagDefault));
  CodecBytes bytes;
  if (!args[0]->IsUndefined() && !bytes.Get(args[0])) return CodecError(iso);
  CodecOutput out{iso, {}};
  int32_t result = decoder->owner->decoder_host.decode(decoder->state, bytes.data,
      bytes.size, args[1]->IsTrue(), WriteCodecString, &out);
  if (result || out.text.IsEmpty()) return CodecError(iso, result == 2);
  args.GetReturnValue().Set(out.text);
}

void OpenDecoder(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *iso = args.GetIsolate();
  if (!args[0]->IsString() || !args[1]->IsUint32()) return CodecError(iso);
  auto decoder = std::make_unique<SpinonDecoder>();
  decoder->owner = static_cast<SpinonV8Runtime *>(iso->GetData(0));
  v8::String::Utf8Value label(iso, args[0]);
  if (!*label) return CodecError(iso, true);
  CodecOutput out{iso, {}};
  decoder->state = decoder->owner->decoder_host.open(
      reinterpret_cast<const uint8_t *>(*label), label.length(), args[1].As<v8::Uint32>()->Value(),
      WriteCodecString, &out);
  if (!decoder->state || out.text.IsEmpty()) return CodecError(iso, true);
  auto context = iso->GetCurrentContext();
  auto *ptr = decoder.get();
  auto data = v8::External::New(iso, ptr, v8::kExternalPointerTypeTagDefault);
  v8::Local<v8::Function> function;
  if (!v8::Function::New(context, DecodeText, data, 2, v8::ConstructorBehavior::kThrow)
           .ToLocal(&function) ||
      !function->CreateDataProperty(context, v8::String::NewFromUtf8Literal(iso, "encoding"),
          out.text).FromMaybe(false)) return;
  ptr->owner->decoders.emplace(ptr, std::move(decoder));
  ptr->handle.Reset(iso, function);
  ptr->handle.SetWeak(ptr, ReleaseDecoder, v8::WeakCallbackType::kParameter);
  args.GetReturnValue().Set(function);
}

constexpr char kEncodingSource[] =
#include "spinon_encoding_facade.inc"
;
}  // namespace

extern "C" int32_t spinon_v8_runtime_enable_encoding(
    SpinonV8Runtime *runtime, const SpinonDecoderHost *host) {
  if (!runtime || !host || !host->open || !host->decode || !host->close ||
      runtime->decoder_host.open || !runtime->tasks_enabled) return -1;
  auto *iso = runtime->isolate;
  v8::Isolate::Scope entered(iso);
  v8::HandleScope scope(iso);
  auto context = runtime->context.Get(iso);
  v8::Context::Scope current(context);
  v8::TryCatch caught(iso);
  auto source = v8::String::NewFromUtf8Literal(iso, kEncodingSource);
  v8::Local<v8::Script> script;
  v8::Local<v8::Value> setup;
  v8::Local<v8::Function> encode, open;
  if (!v8::Script::Compile(context, source).ToLocal(&script) ||
      !script->Run(context).ToLocal(&setup) || !setup->IsFunction() ||
      !v8::Function::New(context, EncodeUtf8).ToLocal(&encode) ||
      !v8::Function::New(context, OpenDecoder).ToLocal(&open)) return -1;
  runtime->decoder_host = *host;
  v8::Local<v8::Value> args[] = {encode, open};
  return setup.As<v8::Function>()->Call(context, context->Global(), 2, args).IsEmpty() ? -1 : 0;
}
