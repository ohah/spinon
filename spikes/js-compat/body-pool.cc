#include "../../native/v8/src/spinon_body_pool.h"
#include <libplatform/libplatform.h>
#include <cstdio>
#include <memory>

// 별도 시험 바이너리만 저메모리 알림으로 약한 핸들 회수를 유도한다.
static bool Run(v8::Isolate *iso, v8::Local<v8::Context> context, const char *source) {
  v8::HandleScope handles(iso);
  v8::TryCatch caught(iso);
  v8::Local<v8::Script> script;
  v8::Local<v8::Value> result;
  if (!v8::Script::Compile(context, v8::String::NewFromUtf8(iso, source).ToLocalChecked())
           .ToLocal(&script) ||
      !script->Run(context).ToLocal(&result)) {
    if (caught.HasCaught()) std::fprintf(stderr, "%s\n", *v8::String::Utf8Value(iso, caught.Exception()));
    return false;
  }
  return result->IsTrue();
}

static bool Check(v8::Isolate *iso) {
  v8::Isolate::Scope entered(iso);
  v8::HandleScope scope(iso);
  auto context = v8::Context::New(iso);
  v8::Context::Scope active(context);
  SpinonBodyPool pool;
  auto data = v8::External::New(iso, &pool, v8::kExternalPointerTypeTagDefault);
  auto resize = v8::Function::New(context, SpinonBodyPool::Resize, data, 3,
                                  v8::ConstructorBehavior::kThrow).ToLocalChecked();
  if (!context->Global()->Set(context, v8::String::NewFromUtf8Literal(iso, "resize"), resize)
           .FromMaybe(false)) return false;
  if (!Run(iso, context, R"JS(
    function check(value) {if (!value) throw Error('기대하지 않은 세션 본문 합계');}
    const limit=64*1024*1024, pinned={};
    const key=resize(pinned,0,1);
    check(key>0);
    check(resize({},key,0)===undefined);
    check(resize(pinned,key,limit+1)===undefined);
    check(resize(pinned,key,limit)===key);
    check(resize({},0,1)===undefined);
    check(resize(pinned,key,1)===key);
    check(resize({},0,0)===0);
    function fill() {
      const items=[];
      for(let n=1;n<65536;++n) {
        const owner={};
        items.push(owner);
        check(resize(owner,0,1)>0);
      }
      check(resize({},0,1)===undefined);
      check(resize(pinned,key,limit-65535)===key);
      check(resize(pinned,key,limit-65534)===undefined);
      check(resize(pinned,key,1)===key);
      return items;
    }
    true
  )JS")) return false;
  for (int i = 0; i < 10; ++i) {
    if (!Run(iso, context, "globalThis.held=fill();true")) return false;
    iso->LowMemoryNotification();
    if (!Run(iso, context, "check(resize({},0,1)===undefined);held=null;true")) return false;
    iso->LowMemoryNotification();
    if (!Run(iso, context, R"JS(
      check(resize(pinned,key,limit)===key);
      check(resize(pinned,key,1)===key);
      true
    )JS")) return false;
  }
  if (!Run(iso, context, R"JS(
    check(resize(pinned,key,0)===0);
    check(resize(pinned,key,1)===undefined);
    check(resize(pinned,0,limit)>0);
    true
  )JS")) return false;
  pool.Clear();
  return true;
}

int main() {
  auto platform = v8::platform::NewDefaultPlatform();
  v8::V8::InitializePlatform(platform.get());
  v8::V8::Initialize();
  std::unique_ptr<v8::ArrayBuffer::Allocator> allocator(v8::ArrayBuffer::Allocator::NewDefaultAllocator());
  v8::Isolate::CreateParams params;
  params.array_buffer_allocator = allocator.get();
  auto *iso = v8::Isolate::New(params);
  bool ok = Check(iso);
  iso->Dispose();
  v8::V8::Dispose();
  v8::V8::DisposePlatform();
  if (!ok) return 1;
  std::puts("pool=67108864 slots=65536 collection_rounds=10 retained=1");
}
