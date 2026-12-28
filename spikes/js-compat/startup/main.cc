#include <array>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <libplatform/libplatform.h>
#include <memory>
#include <string>
#include <v8.h>
#include <vector>

namespace {
using Clock = std::chrono::steady_clock;
using Compiler = v8::ScriptCompiler;
using Cache = Compiler::CachedData;
using Alloc = v8::ArrayBuffer::Allocator;
struct Bundle {
  const char *name, *raw, *rawHash, *min, *minHash;
};
#include "startup.inc"

#if !defined(__aarch64__)
#error ARM64 only
#elif defined(__ANDROID__)
constexpr auto target = "android";
#elif defined(__APPLE__)
constexpr auto target = "ios";
#endif

void Check(bool ok, const char *stage) {
  if (!ok) {
    std::fprintf(stderr, "실패 %s\n", stage);
    std::exit(1);
  }
}
long long Ns(Clock::time_point start, Clock::time_point end = Clock::now()) {
  return std::chrono::duration_cast<std::chrono::nanoseconds>(end - start).count();
}

enum Mode { Raw, Min, Code, Snapshot };
constexpr const char *names[] = {"raw", "min", "cache", "snapshot"};
constexpr const char *fields[] = {"revision", "version", "tag", "flags",
                                  "target",   "cpu",     "sha", "kind"};
using Key = std::array<std::string, std::size(fields)>;

Key Identity(const Bundle &b, Mode mode) {
  return {kRevision,
          v8::V8::GetVersion(),
          std::to_string(Compiler::CachedDataVersionTag()),
          "default",
          target,
          "arm64",
          b.minHash,
          names[mode]};
}

v8::Local<v8::Script> Compile(v8::Local<v8::Context> ctx, const char *text,
                              const Cache *cache = nullptr, bool reject = false) {
  auto code = v8::String::NewFromUtf8(v8::Isolate::GetCurrent(), text).ToLocalChecked();
  Compiler::Source source(code, cache ? new Cache(cache->data, cache->length) : nullptr);
  auto option = cache ? Compiler::kConsumeCodeCache : Compiler::kNoCompileOptions;
  auto script = Compiler::Compile(ctx, &source, option).ToLocalChecked();
  if (cache)
    Check(source.GetCachedData()->rejected == reject, "코드 캐시 채택");
  return script;
}

struct Artifacts {
  std::unique_ptr<Cache> code;
  v8::StartupData snapshot{};
  ~Artifacts() { delete[] snapshot.data; }
};

void Prepare(const Bundle &b, v8::Isolate::CreateParams &params, Artifacts &data) {
  auto begin = Clock::now();
  auto *iso = v8::Isolate::New(params);
  long long serialize;
  {
    v8::Isolate::Scope active(iso);
    v8::HandleScope handles(iso);
    auto ctx = v8::Context::New(iso);
    v8::Context::Scope entered(ctx);
    auto script = Compile(ctx, b.min);
    Check(!script->Run(ctx).IsEmpty(), "캐시 초기화");
    auto start = Clock::now();
    data.code.reset(Compiler::CreateCodeCache(script->GetUnboundScript()));
    serialize = Ns(start);
    Check(data.code && data.code->length > 4, "캐시 생성");
  }
  iso->Dispose();
  auto middle = Clock::now();
  long long freeze;
  {
    v8::SnapshotCreator creator(params);
    {
      auto *engine = creator.GetIsolate();
      v8::HandleScope handles(engine);
      auto ctx = v8::Context::New(engine);
      v8::Context::Scope entered(ctx);
      Check(!Compile(ctx, b.min)->Run(ctx).IsEmpty(), "스냅샷 초기화");
      creator.SetDefaultContext(ctx);
    }
    auto start = Clock::now();
    data.snapshot = creator.CreateBlob(v8::SnapshotCreator::FunctionCodeHandling::kKeep);
    freeze = Ns(start);
  }
  auto done = Clock::now();
  Check(data.snapshot.data && data.snapshot.raw_size > 80, "스냅샷 생성");
  std::printf(
      R"({"cacheBytes":%d,"prepareNs":%lld,"serializeNs":%lld,"snapshotBytes":%d,"createNs":%lld,"freezeNs":%lld})"
      "\n",
      data.code->length, Ns(begin, middle), serialize, data.snapshot.raw_size, Ns(middle, done),
      freeze);
}

// 고정 revision의 헤더에서 버전만 바꾼다. 이 복사본들은 생성자나 컴파일러에 전달하지 않는다.
void ProbeVersions(v8::Isolate::CreateParams &params, const Artifacts &data) {
  auto *iso = v8::Isolate::New(params);
  {
    v8::Isolate::Scope active(iso);
    v8::HandleScope handles(iso);
    Check(data.code->CompatibilityCheck(iso) == Cache::kSuccess, "코드 캐시 버전");
    std::vector<uint8_t> bytes(data.code->data, data.code->data + data.code->length);
    bytes[4] ^= 1;
    Cache altered(bytes.data(), data.code->length);
    auto reason = altered.CompatibilityCheck(iso);
    Check(reason == Cache::kVersionMismatch, "코드 캐시 버전 불일치");
    Check(data.snapshot.IsValid(), "스냅샷 버전");
    std::string blob(data.snapshot.data, data.snapshot.raw_size);
    blob[16] ^= 1;
    v8::StartupData other{blob.data(), data.snapshot.raw_size};
    Check(!other.IsValid(), "스냅샷 버전 불일치");
    std::printf(R"({"cache":0,"changedCache":%d,"snapshot":true,"changedSnapshot":false})"
                "\n",
                int(reason));
  }
  iso->Dispose();
}

void Trial(const Bundle &b, Alloc *allocator, Artifacts &data, Mode request, int round, int seed,
           int changed = -1, bool reject = false) {
  Mode mode = request;
  if (request == Code || request == Snapshot) {
    auto stored = Identity(b, request);
    if (changed >= 0)
      stored[changed] += "!";
    if (stored != Identity(b, request))
      mode = Min;
  }
  const char *source = mode == Raw ? b.raw : b.min;
  std::string longer;
  if (reject) {
    longer = std::string(source) + " ";
    source = longer.c_str();
  }
  auto want = std::string(kExpected) + std::to_string(seed);
  v8::Isolate::CreateParams params;
  params.array_buffer_allocator = allocator;
  if (mode == Snapshot)
    params.snapshot_blob = &data.snapshot;
  auto start = Clock::now();
  auto *iso = v8::Isolate::New(params);
  auto created = Clock::now();
  {
    v8::Isolate::Scope active(iso);
    v8::HandleScope handles(iso);
    auto ctx = v8::Context::New(iso);
    v8::Context::Scope entered(ctx);
    auto ready = Clock::now(), compiled = ready, evaluated = ready;
    if (mode != Snapshot) {
      auto script = Compile(ctx, source, mode == Code ? data.code.get() : nullptr, reject);
      compiled = Clock::now();
      Check(!script->Run(ctx).IsEmpty(), "초기 실행");
      evaluated = Clock::now();
    }
    auto read =
        ctx->Global()->Get(ctx, v8::String::NewFromUtf8Literal(iso, "readRows")).ToLocalChecked();
    Check(read->IsFunction(), "호출 함수");
    v8::Local<v8::Value> arg = v8::Integer::New(iso, seed);
    auto value = read.As<v8::Function>()->Call(ctx, ctx->Global(), 1, &arg).ToLocalChecked();
    v8::String::Utf8Value result(iso, value);
    Check(value->IsString() && *result && std::string(*result, result.length()) == want,
          "일치와 격리");
    auto end = Clock::now();
    std::printf(
        R"({"round":%d,"seed":%d,"request":"%s","mode":"%s","changed":"%s","cache":"%s","value":"%s","ns":[%lld,%lld,)",
        round, seed, names[request], names[mode], changed < 0 ? "" : fields[changed],
        mode != Code ? "none"
        : reject     ? "rejected"
                     : "accepted",
        *result, Ns(start, created), Ns(created, ready));
    if (mode == Snapshot)
      std::printf("null,null,");
    else
      std::printf("%lld,%lld,", Ns(ready, compiled), Ns(compiled, evaluated));
    std::printf("%lld,%lld]}\n", Ns(evaluated, end), Ns(start, end));
  }
  iso->Dispose();
}
} // namespace

int main(int argc, char **argv) {
  if (argc != 2)
    return 2;
  const Bundle *input = nullptr;
  for (auto &b : bundles)
    if (std::strcmp(b.name, argv[1]) == 0)
      input = &b;
  if (!input)
    return 2;
  auto start = Clock::now();
  auto platform = v8::platform::NewDefaultPlatform();
  v8::V8::InitializePlatform(platform.get());
  v8::V8::Initialize();
  auto init = Ns(start);
  std::printf(
      R"({"target":"%s","cpu":"arm64","revision":"%s","version":"%s","tag":%u,"flags":"default","bundler":"%s","raw":"%s","min":"%s","initNs":%lld})"
      "\n",
      target, kRevision, v8::V8::GetVersion(), Compiler::CachedDataVersionTag(), input->name,
      input->rawHash, input->minHash, init);
  {
    std::unique_ptr<Alloc> allocator(Alloc::NewDefaultAllocator());
    v8::Isolate::CreateParams params;
    params.array_buffer_allocator = allocator.get();
    Artifacts data;
    Prepare(*input, params, data);
    ProbeVersions(params, data);
    int seed = 0;
    for (auto mode : {Code, Snapshot}) {
      for (unsigned j = 0; j < std::size(fields); ++j)
        Trial(*input, allocator.get(), data, mode, -3, ++seed, j);
    }
    Trial(*input, allocator.get(), data, Code, -3, ++seed, -1, true);
    for (int round = -2; round < 12; ++round) {
      for (int j = 0; j < 4; ++j)
        Trial(*input, allocator.get(), data, Mode((round + 4 + j) % 4), round, ++seed);
    }
  }
  v8::V8::Dispose();
  v8::V8::DisposePlatform();
}
