// 소유 스레드에서만 호출한다. 전송 계층은 메타데이터와 바이트를 복사한다.
namespace {
void NetworkStart(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *iso = args.GetIsolate();
  auto *runtime = static_cast<SpinonV8Runtime *>(iso->GetData(0));
  if (!runtime || !runtime->network_start || !args[0]->IsUint32() ||
      !args[1]->IsString() || args[1].As<v8::String>()->Length() > 32768) return;
  CodecBytes body;
  if (!body.Get(args[2]) || body.size > 1048576) return;
  v8::String::Utf8Value meta(iso, args[1]);
  if (!*meta || meta.length() > 32768) return;
  args.GetReturnValue().Set(runtime->network_start(runtime->network_user,
      args[0].As<v8::Uint32>()->Value(), reinterpret_cast<const uint8_t *>(*meta),
      meta.length(), body.data, body.size) == 0);
}

void ValidatePng(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *runtime = static_cast<SpinonV8Runtime *>(args.GetIsolate()->GetData(0));
  CodecBytes body;
  const bool valid = runtime && runtime->png_validator && args[0]->IsUint8Array() &&
      body.Get(args[0]) && body.size >= 33 && body.size <= 262144 &&
      runtime->png_validator(body.data, body.size) == 0;
  args.GetReturnValue().Set(valid);
}

void NetworkCancel(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *runtime = static_cast<SpinonV8Runtime *>(args.GetIsolate()->GetData(0));
  if (runtime && runtime->network_cancel && args[0]->IsUint32())
    runtime->network_cancel(runtime->network_user, args[0].As<v8::Uint32>()->Value());
}
}

extern "C" int32_t spinon_v8_runtime_png_validator(SpinonV8Runtime *runtime,
    SpinonPngValidator validate) {
  if (!runtime || !runtime->network_start || !validate ||
      runtime->png_validator || runtime->fetch_objects_enabled) return -1;
  runtime->png_validator = validate;
  return 0;
}

extern "C" int32_t spinon_v8_runtime_network_host(SpinonV8Runtime *runtime, void *user,
    SpinonNetworkStart start, SpinonNetworkCancel cancel) {
  if (!runtime || !user || !start || !cancel || runtime->network_start ||
      runtime->fetch_objects_enabled) return -1;
  runtime->network_start = start;
  runtime->network_cancel = cancel;
  runtime->network_user = user;
  return 0;
}

extern "C" int32_t spinon_v8_runtime_network_reply(SpinonV8Runtime *runtime, uint32_t id,
    const uint8_t *meta, size_t length, const uint8_t *data, size_t size) {
  if (!runtime || runtime->network_reply.IsEmpty() || runtime->document_collection_poisoned ||
      !id || length > 32768 || size > 1048576 || (size && !data) || (length && !meta)) return -1;
  auto *iso = runtime->isolate;
  v8::Isolate::Scope entered(iso);
  runtime->error.clear();
  runtime->was_terminated = false;
  {
    v8::HandleScope scope(iso);
    auto context = runtime->context.Get(iso);
    v8::Context::Scope current(context);
    v8::TryCatch caught(iso);
    v8::Local<v8::String> text = v8::String::Empty(iso);
    if (length && !v8::String::NewFromUtf8(iso, reinterpret_cast<const char *>(meta),
          v8::NewStringType::kNormal, static_cast<int>(length)).ToLocal(&text)) return -1;
    auto bytes = v8::ArrayBuffer::New(iso, size);
    if (size) std::memcpy(bytes->Data(), data, size);
    v8::Local<v8::Value> args[] = {v8::Integer::NewFromUnsigned(iso, id), text,
                                   v8::Uint8Array::New(bytes, 0, size)};
    if (runtime->network_reply.Get(iso)->Call(context, v8::Undefined(iso), 3, args).IsEmpty()) {
      runtime->was_terminated = caught.HasTerminated();
      runtime->error = "전송 응답 콜백 실행 실패";
    }
    if (!runtime->was_terminated) iso->PerformMicrotaskCheckpoint();
  }
  FinishTaskDiagnostics(runtime);
  CollectDocumentAtSafePoint(runtime);
  return runtime->error.empty() && !runtime->was_terminated ? 0 : -1;
}
