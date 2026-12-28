namespace {
void SubmitSettings(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *iso = args.GetIsolate();
  auto *runtime = static_cast<SpinonV8Runtime *>(iso->GetData(0));
  if (!runtime || !runtime->settings_submit || !args[0]->IsUint32() || !args[1]->IsString() ||
      args[1].As<v8::String>()->Length() > 409600) return;
  v8::String::Utf8Value text(iso, args[1]);
  if (!*text || text.length() > 409600) return;
  args.GetReturnValue().Set(runtime->settings_submit(runtime->settings_user,
      args[0].As<v8::Uint32>()->Value(), reinterpret_cast<const uint8_t *>(*text), text.length()) == 0);
}
}

extern "C" int32_t spinon_v8_runtime_settings_host(SpinonV8Runtime *runtime, void *user,
    SpinonSettingsSubmit submit) {
  if (!runtime || !user || !submit || runtime->settings_submit) return -1;
  auto *iso = runtime->isolate;
  v8::Isolate::Scope entered(iso);
  v8::HandleScope scope(iso);
  auto context = runtime->context.Get(iso);
  v8::Context::Scope current(context);
  v8::TryCatch caught(iso);
  constexpr char code[] =
    "((submit) => { 'use strict';\n"
#include "spinon_settings_facade.inc"
    "\nreturn installSettings(submit); })";
  v8::Local<v8::Script> script;
  v8::Local<v8::Value> factory, reply;
  v8::Local<v8::Function> send;
  if (!v8::Script::Compile(context,v8::String::NewFromUtf8Literal(iso,code)).ToLocal(&script) ||
      !script->Run(context).ToLocal(&factory) || !factory->IsFunction() ||
      !v8::Function::New(context,SubmitSettings).ToLocal(&send)) return -1;
  v8::Local<v8::Value> args[] = {send};
  if (!factory.As<v8::Function>()->Call(context,v8::Undefined(iso),1,args).ToLocal(&reply) ||
      !reply->IsFunction()) return -1;
  runtime->settings_reply.Reset(iso,reply.As<v8::Function>());
  runtime->settings_submit = submit;
  runtime->settings_user = user;
  return 0;
}

extern "C" int32_t spinon_v8_runtime_settings_reply(SpinonV8Runtime *runtime, uint32_t id,
    const uint8_t *data, size_t length) {
  if (!runtime || runtime->settings_reply.IsEmpty() || runtime->document_collection_poisoned ||
      !id || !length || length > 409600 || !data) return -1;
  auto *iso = runtime->isolate;
  v8::Isolate::Scope entered(iso);
  runtime->error.clear();
  runtime->was_terminated = false;
  {
    v8::HandleScope scope(iso);
    auto context = runtime->context.Get(iso);
    v8::Context::Scope current(context);
    v8::TryCatch caught(iso);
    v8::Local<v8::String> text;
    if (!v8::String::NewFromUtf8(iso,reinterpret_cast<const char *>(data),
          v8::NewStringType::kNormal,static_cast<int>(length)).ToLocal(&text)) return -1;
    v8::Local<v8::Value> args[] = {v8::Integer::NewFromUnsigned(iso,id),text};
    if (runtime->settings_reply.Get(iso)->Call(context,v8::Undefined(iso),2,args).IsEmpty()) {
      runtime->was_terminated = caught.HasTerminated();
      runtime->error = "설정 결과 콜백 실행 실패";
    }
    if (!runtime->was_terminated) iso->PerformMicrotaskCheckpoint();
  }
  FinishTaskDiagnostics(runtime);
  CollectDocumentAtSafePoint(runtime);
  return runtime->error.empty() && !runtime->was_terminated ? 0 : -1;
}
