// 확장 소스는 별도로 컴파일한다. JS 문자열은 작업 스레드로 넘기기 전에 복사한다.
namespace {
#include "extension_registry.h"

void NativeExtension(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *iso = args.GetIsolate();
  auto *runtime = static_cast<SpinonV8Runtime *>(iso->GetData(0));
  if (!runtime || !args[0]->IsUint32()) return;
  auto &worker = runtime->extension;
  const uint32_t command = args[0].As<v8::Uint32>()->Value();
  if (command == 0) {
    if (!args[1]->IsString() || args[1].As<v8::String>()->Length() != 64 ||
        !args[2]->IsString() || args[2].As<v8::String>()->Length() > 48 ||
        !args[3]->IsString() || args[3].As<v8::String>()->Length() > spinon_module::max_bytes) return;
    v8::String::Utf8Value id(iso, args[1]), method(iso, args[2]), text(iso, args[3]);
    if (!*id || !*method || !*text || text.length() > spinon_module::max_bytes) return;
    if (std::string_view(*id,id.length()) != module_id) {
      args.GetReturnValue().Set(-1);
      return;
    }
    if (!registered(std::string_view(*method,method.length()))) return;
    auto n = worker.submit(std::string(*method,method.length()),std::string(*text,text.length()));
    args.GetReturnValue().Set(v8::Integer::NewFromUnsigned(iso,n));
    return;
  }
  if (!args[1]->IsUint32()) return;
  const uint32_t ticket = args[1].As<v8::Uint32>()->Value();
  if (command == 2) worker.cancel(ticket);
  if (command != 1) return;
  const auto value = worker.take(ticket);
  v8::Local<v8::String> result;
  if (!v8::String::NewFromUtf8(iso,value.data(),v8::NewStringType::kNormal,
        static_cast<int>(value.size())).ToLocal(&result)) return;
  v8::String::Utf8Value check(iso,result);
  if (*check && std::string_view(*check,check.length()) == value) args.GetReturnValue().Set(result);
}
}
