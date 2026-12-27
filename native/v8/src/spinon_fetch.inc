// 전송 계층을 설치하지 않는다. 요청과 응답 객체는 지속 세션의 기본형에만 의존한다.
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
      "(() => { 'use strict';\n"
#include "spinon_headers.inc"
#include "spinon_streams.inc"
#include "spinon_binary.inc"
#include "spinon_multipart.inc"
#include "spinon_fetch_objects.inc"
      "\n})();";
  v8::Local<v8::Script> script;
  if (!v8::Script::Compile(context, v8::String::NewFromUtf8Literal(iso, kSource)).ToLocal(&script) ||
      script->Run(context).IsEmpty()) return -1;
  runtime->fetch_objects_enabled = true;
  return 0;
}
