namespace {
constexpr char kUrlSource[] =
#include "spinon_url_facade.inc"
;

void TransformURL(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *iso = args.GetIsolate();
  auto *runtime = static_cast<SpinonV8Runtime *>(iso->GetData(0));
  if (!args[0]->IsString() || !runtime->url) return CodecError(iso);
  v8::String::Utf8Value input(iso, args[0]);
  if (!*input) return CodecError(iso, true);
  CodecOutput out{iso, {}};
  const int32_t status = runtime->url(reinterpret_cast<const uint8_t *>(*input),
                                      input.length(), WriteCodecString, &out);
  if (status || out.text.IsEmpty()) return CodecError(iso, status == 2);
  args.GetReturnValue().Set(out.text);
}
}  // namespace

extern "C" int32_t spinon_v8_runtime_enable_url(
    SpinonV8Runtime *runtime, SpinonUrlCallback callback) {
  if (!runtime || !runtime->tasks_enabled || runtime->url || !callback) return -1;
  auto *iso = runtime->isolate;
  v8::Isolate::Scope entered(iso);
  v8::HandleScope scope(iso);
  auto context = runtime->context.Get(iso);
  v8::Context::Scope current(context);
  v8::TryCatch caught(iso);
  auto source = v8::String::NewFromUtf8Literal(iso, kUrlSource);
  v8::Local<v8::Script> script;
  v8::Local<v8::Value> setup;
  v8::Local<v8::Function> transform;
  if (!v8::Script::Compile(context, source).ToLocal(&script) ||
      !script->Run(context).ToLocal(&setup) || !setup->IsFunction() ||
      !v8::Function::New(context, TransformURL).ToLocal(&transform)) return -1;
  runtime->url = callback;
  v8::Local<v8::Value> args[] = {transform, runtime->install_dom_addresses.Get(iso)};
  runtime->install_dom_addresses.Reset();
  return setup.As<v8::Function>()->Call(context, context->Global(), 2, args).IsEmpty() ? -1 : 0;
}
