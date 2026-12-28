// 빌드가 전송 호스트를 지정한 경우에만 fetch를 기본 객체와 함께 설치한다.
extern "C" int32_t spinon_v8_runtime_enable_fetch_objects(SpinonV8Runtime *runtime) {
  if (!runtime || runtime->fetch_objects_enabled || !runtime->tasks_enabled ||
      !runtime->url || !runtime->decoder_host.open) return -1;
  auto *iso = runtime->isolate;
  v8::Isolate::Scope entered(iso);
  v8::HandleScope scope(iso);
  auto context = runtime->context.Get(iso);
  v8::Context::Scope current(context);
  v8::TryCatch caught(iso);
  constexpr char kSource[] =
      "((submitNetwork, cancelNetwork, resizeBody) => { 'use strict';\n"
#include "spinon_headers.inc"
#include "spinon_streams.inc"
#include "spinon_byob.inc"
#include "spinon_live_bytes.inc"
#include "spinon_binary.inc"
#include "spinon_multipart.inc"
#include "spinon_response_stream.inc"
#include "spinon_fetch_objects.inc"
#include "spinon_network_facade.inc"
      "\n});";
  v8::Local<v8::Script> script;
  v8::Local<v8::Value> factory, reply;
  if (!v8::Script::Compile(context, v8::String::NewFromUtf8Literal(iso, kSource)).ToLocal(&script) ||
      !script->Run(context).ToLocal(&factory) || !factory->IsFunction()) return -1;
  auto pool = v8::External::New(iso, &runtime->body_pool, v8::kExternalPointerTypeTagDefault);
  v8::Local<v8::Function> resize;
  if (!v8::Function::New(context, SpinonBodyPool::Resize, pool, 3,
                         v8::ConstructorBehavior::kThrow).ToLocal(&resize)) return -1;
  v8::Local<v8::Value> args[] = {v8::Undefined(iso), v8::Undefined(iso), resize};
  if (runtime->network_start) {
    v8::Local<v8::Function> start, cancel;
    if (!v8::Function::New(context, NetworkStart).ToLocal(&start) ||
        !v8::Function::New(context, NetworkCancel).ToLocal(&cancel)) return -1;
    args[0] = start;
    args[1] = cancel;
    if (runtime->png_validator) {
      v8::Local<v8::Value> spinon, internal;
      v8::Local<v8::Function> validate;
      if (!context->Global()->Get(context, v8::String::NewFromUtf8Literal(iso,"spinon")).ToLocal(&spinon) ||
          !spinon->IsObject() ||
          !spinon.As<v8::Object>()->Get(context, v8::String::NewFromUtf8Literal(iso,"__internal")).ToLocal(&internal) ||
          !internal->IsObject() ||
          !v8::Function::New(context, ValidatePng, {}, 1, v8::ConstructorBehavior::kThrow).ToLocal(&validate) ||
          !internal.As<v8::Object>()->DefineOwnProperty(context,
              v8::String::NewFromUtf8Literal(iso,"validatePng"),validate,
              static_cast<v8::PropertyAttribute>(v8::ReadOnly | v8::DontEnum | v8::DontDelete)).FromMaybe(false))
        return -1;
    }
  }
  if (!factory.As<v8::Function>()->Call(context, v8::Undefined(iso), 3, args).ToLocal(&reply)) return -1;
  if (runtime->network_start) {
    if (!reply->IsFunction()) return -1;
    runtime->network_reply.Reset(iso, reply.As<v8::Function>());
  }
  runtime->fetch_objects_enabled = true;
  return 0;
}
