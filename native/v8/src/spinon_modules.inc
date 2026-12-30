// 모듈은 한 세션의 Isolate에 귀속된다. 로컬 디스크나 네트워크를 다시 조회하지 않는다.
namespace spinon_modules {
using v8::Context;
using v8::Data;
using v8::FixedArray;
using v8::Isolate;
using v8::Local;
using v8::MaybeLocal;
using v8::Module;
using v8::Promise;
using v8::String;
using v8::Value;

SpinonV8Runtime *Owner(Isolate *isolate) {
  return static_cast<SpinonV8Runtime *>(isolate->GetData(0));
}

std::u16string Key(Isolate *isolate, Local<String> value) {
  String::Value text(isolate, value);
  if (!*text) return {};
  return std::u16string(*text, *text + text.length());
}

Local<Value> Missing(Isolate *isolate) {
  return v8::Exception::TypeError(String::NewFromUtf8Literal(
      isolate, "활성 그래프에 등록되지 않은 모듈 요청입니다"));
}

SpinonModuleRecord *Find(Isolate *isolate, Local<Module> module) {
  for (auto &record : Owner(isolate)->modules) {
    if (record.module == module) return &record;
  }
  return nullptr;
}

MaybeLocal<Module> Resolve(Local<Context> context, Local<String> specifier,
                           Local<FixedArray> attributes, Local<Module> from) {
  auto *isolate = Isolate::GetCurrent();
  auto *record = Find(isolate, from);
  if (record && attributes->Length() == 0) {
    auto it = record->eager.find(Key(isolate, specifier));
    if (it != record->eager.end()) {
      return Owner(isolate)->modules[it->second].module.Get(isolate);
    }
  }
  isolate->ThrowException(Missing(isolate));
  return {};
}

void Meta(Local<Context> context, Local<Module> module, Local<v8::Object> meta) {
  auto *isolate = Isolate::GetCurrent();
  auto *record = Find(isolate, module);
  if (!record || !meta->CreateDataProperty(context, String::NewFromUtf8Literal(isolate, "url"),
                                            record->url.Get(isolate)).FromMaybe(false)) {
    if (!isolate->IsExecutionTerminating()) isolate->ThrowException(Missing(isolate));
  }
}

// 최초 실행만 Evaluate를 호출한다. 예외는 이후의 import에서도 동일한 객체로 전달한다.
bool Evaluate(Local<Context> context, Local<Module> module) {
  auto *isolate = Isolate::GetCurrent();
  if (module->GetStatus() == Module::kInstantiated) {
    Local<Promise> result;
    if (!module->Evaluate(context).ToLocal(&result)) return false;
    if (result->State() == Promise::kRejected) {
      result->MarkAsHandled();
      isolate->ThrowException(result->Result());
      return false;
    }
  }
  if (module->GetStatus() == Module::kEvaluated) return true;
  if (module->GetStatus() == Module::kErrored) isolate->ThrowException(module->GetException());
  else isolate->ThrowException(Missing(isolate));
  return false;
}

void EvaluateLater(const v8::FunctionCallbackInfo<Value> &args) {
  auto *isolate = args.GetIsolate();
  auto index = args.Data().As<v8::Uint32>()->Value();
  auto &modules = Owner(isolate)->modules;
  if (index >= modules.size()) {
    isolate->ThrowException(Missing(isolate));
    return;
  }
  auto module = modules[index].module.Get(isolate);
  // 정적 자식 코드도 Evaluate 안에서 실행되므로 그 전에 묶음 전체를 적용한다.
  auto *runtime = Owner(isolate);
  if (module->GetStatus() == Module::kInstantiated && runtime->activate_module) {
    for (const auto &pending : runtime->waiting_modules) {
      if (pending.first == index) {
        args.GetReturnValue().Set(pending.second.Get(isolate)->GetPromise());
        return;
      }
    }
    int32_t status = runtime->activate_module(runtime->user_data, index);
    if (status == 1 && runtime->frames_enabled) {
      Local<Promise::Resolver> resolver;
      if (!Promise::Resolver::New(isolate->GetCurrentContext()).ToLocal(&resolver)) return;
      runtime->waiting_modules.emplace_back(index, v8::Global<Promise::Resolver>(isolate, resolver));
      args.GetReturnValue().Set(resolver->GetPromise());
      return;
    }
    if (status != 0) {
      isolate->ThrowException(v8::Exception::Error(String::NewFromUtf8Literal(
          isolate, "지연 모듈의 스타일을 적용하지 못했습니다")));
      return;
    }
  }
  if (Evaluate(isolate->GetCurrentContext(), module)) {
    args.GetReturnValue().Set(module->GetModuleNamespace());
  }
}

// 앱의 requestAnimationFrame 번호를 쓰지 않는다. 청크당 하나의 대기 항목을
// 유지하고, 이번 프레임 도중 추가되는 요청은 다음 프레임으로 넘긴다.
bool ResumeStyles(SpinonV8Runtime *runtime, Local<Context> context) {
  auto *isolate = runtime->isolate;
  auto pending = std::exchange(runtime->waiting_modules, {});
  for (auto &[index, handle] : pending) {
    v8::HandleScope inner(isolate);
    int32_t status = runtime->activate_module(runtime->user_data, index);
    if (status == 1) {
      runtime->waiting_modules.emplace_back(index, std::move(handle));
      continue;
    }
    auto resolver = handle.Get(isolate);
    auto module = runtime->modules[index].module.Get(isolate);
    Local<Value> failure;
    if (status == 0) {
      v8::TryCatch caught(isolate);
      if (Evaluate(context, module)) {
        if (resolver->Resolve(context, module->GetModuleNamespace()).IsNothing()) return false;
        continue;
      }
      if (caught.HasTerminated() || !caught.HasCaught()) return false;
      failure = caught.Exception();
    } else {
      failure = v8::Exception::Error(String::NewFromUtf8Literal(
          isolate, "지연 모듈의 스타일을 표시하지 못했습니다"));
    }
    if (resolver->Reject(context, failure).IsNothing()) return false;
  }
  return true;
}

MaybeLocal<Promise> Import(Local<Context> context, Local<Data> options,
                           Local<Value>, Local<String> specifier, Local<FixedArray> attributes) {
  auto *isolate = Isolate::GetCurrent();
  Local<Promise::Resolver> resolver;
  if (!Promise::Resolver::New(context).ToLocal(&resolver)) return {};
  // sourceURL 주석이나 일반 Script의 이름으로 출발 모듈을 흉내 낼 수 없게 한다.
  if (!options.IsEmpty() && attributes->Length() == 0) {
    for (const auto &record : Owner(isolate)->modules) {
      if (record.origin != options) continue;
      auto it = record.lazy.find(Key(isolate, specifier));
      if (it == record.lazy.end()) break;
      Local<v8::Function> evaluate;
      if (!v8::Function::New(context, EvaluateLater, v8::Uint32::New(isolate, it->second))
               .ToLocal(&evaluate)) return {};
      if (resolver->Resolve(context, v8::Undefined(isolate)).IsNothing()) return {};
      return resolver->GetPromise()->Then(context, evaluate);
    }
  }
  if (resolver->Reject(context, Missing(isolate)).IsNothing()) return {};
  return resolver->GetPromise();
}

std::string Address(SpinonModuleBytes id) {
  static constexpr char digits[] = "0123456789ABCDEF";
  std::string result = "spinon:///chunks/";
  for (size_t i = 0; i < id.len; ++i) {
    const auto c = id.data[i];
    if ((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') ||
        (c >= '0' && c <= '9') || c == '-' || c == '_') {
      result += static_cast<char>(c);
    } else {
      result += '%';
      result += digits[c >> 4];
      result += digits[c & 15];
    }
  }
  return result + ".mjs";
}

MaybeLocal<String> Read(Isolate *isolate, SpinonModuleBytes span) {
  if (!span.data || span.len > String::kMaxLength) return {};
  return String::NewFromUtf8(isolate, reinterpret_cast<const char *>(span.data),
                             v8::NewStringType::kNormal, static_cast<int>(span.len));
}

bool Prepare(SpinonV8Runtime *runtime, Local<Context> context, const SpinonModuleGraph &graph) {
  auto *isolate = runtime->isolate;
  auto &modules = runtime->modules;
  modules.resize(graph.count);
  for (size_t i = 0; i < graph.count; ++i) {
    const auto &input = graph.modules[i];
    if (!input.id.data || !input.id.len || input.id.len > 4096) return false;
    Local<String> url, text;
    if (!String::NewFromUtf8(isolate, Address(input.id).c_str()).ToLocal(&url) ||
        !Read(isolate, input.source).ToLocal(&text)) return false;
    auto token = v8::PrimitiveArray::New(isolate, 1);
    token->Set(isolate, 0, v8::Uint32::New(isolate, i));
    v8::ScriptOrigin origin(url, 0, 0, false, -1, {}, false, false, true, token);
    v8::ScriptCompiler::Source source(text, origin);
    Local<Module> compiled;
    if (!v8::ScriptCompiler::CompileModule(isolate, &source).ToLocal(&compiled)) return false;
#if defined(SPINON_CLI_PREVIEW) && defined(SPINON_EMBEDDED_GRAPH)
    // 개발 모듈은 sourceURL 문자열 대신 엔진이 부여한 실제 스크립트 번호로 추적한다.
    runtime->preview_modules.emplace(compiled->ScriptId(), i);
#endif
    modules[i].module.Reset(isolate, compiled);
    modules[i].origin.Reset(isolate, token);
    modules[i].url.Reset(isolate, url);
  }
  for (size_t i = 0; i < graph.import_count; ++i) {
    const auto &edge = graph.imports[i];
    Local<String> specifier;
    if (edge.from >= modules.size() || edge.to >= modules.size() ||
        !Read(isolate, edge.specifier).ToLocal(&specifier)) return false;
    auto &record = modules[edge.from];
    auto &table = edge.dynamic ? record.lazy : record.eager;
    table.emplace(Key(isolate, specifier), edge.to);
  }
  // 정적 요청의 누락과 여분을 모두 확인한다. 동적 모듈도 연결만 미리 하고 평가는 미룬다.
  for (auto &record : modules) {
    auto module = record.module.Get(isolate);
    auto requests = module->GetModuleRequests();
    auto unused = record.eager;
    for (int i = 0; i < requests->Length(); ++i) {
      auto request = requests->Get(i).As<v8::ModuleRequest>();
      auto specifier = Key(isolate, request->GetSpecifier());
      if (request->GetImportAttributes()->Length() ||
          request->GetPhase() != v8::ModuleImportPhase::kEvaluation ||
          !record.eager.contains(specifier)) return false;
      unused.erase(specifier);
    }
    if (!unused.empty()) return false;
  }
  for (auto &record : modules) {
    auto module = record.module.Get(isolate);
    if (module->GetStatus() == Module::kUninstantiated &&
        !module->InstantiateModule(context, Resolve).FromMaybe(false)) return false;
    if (module->IsGraphAsync()) {
      runtime->error = "최상위 await를 지원하지 않습니다";
      return false;
    }
  }
  return true;
}
}  // namespace spinon_modules

extern "C" int32_t spinon_v8_runtime_eval_graph(SpinonV8Runtime *runtime,
                                                  const SpinonModuleGraph *graph) {
  return spinon_v8_runtime_eval_styled_graph(runtime, graph, nullptr);
}

extern "C" int32_t spinon_v8_runtime_eval_styled_graph(SpinonV8Runtime *runtime,
                                                       const SpinonModuleGraph *graph,
                                                       SpinonModuleActivation activate) {
  if (!runtime || !graph || !graph->modules || !graph->count || graph->count > 1024 ||
      graph->entry >= graph->count || graph->import_count > 16384 ||
      (graph->import_count && !graph->imports)) return -1;
  runtime->was_terminated = false;
  runtime->error.clear();
  if (!runtime->modules.empty() || runtime->document_collection_poisoned) {
    runtime->error = "이미 그래프가 있거나 손상된 세션입니다";
    return -1;
  }
  auto *isolate = runtime->isolate;
  v8::Isolate::Scope isolate_scope(isolate);
  const bool ok = [&]() {
    v8::HandleScope scope(isolate);
    v8::Local<v8::Context> context;
    if (!Enter(runtime, &context)) return false;
    v8::Context::Scope context_scope(context);
    v8::TryCatch caught(isolate);
    auto failure = [&]() {
      runtime->was_terminated = caught.HasTerminated();
      if (caught.HasCaught()) runtime->error = ExceptionText(isolate, caught);
      if (runtime->error.empty()) runtime->error = "모듈의 정적 요청과 그래프가 다릅니다";
      return false;
    };
#if defined(SPINON_CLI_PREVIEW) && defined(SPINON_EMBEDDED_GRAPH)
    isolate->SetCaptureStackTraceForUncaughtExceptions(true, 8);
    runtime->preview_modules.clear();
#endif
    if (!spinon_modules::Prepare(runtime, context, *graph)) {
      runtime->modules.clear();
      return failure();
    }
    runtime->activate_module = activate;
    if (activate && activate(runtime->user_data, graph->entry) != 0) {
      runtime->error = "진입 모듈의 스타일을 적용하지 못했습니다";
      return false;
    }
    isolate->SetHostInitializeImportMetaObjectCallback(spinon_modules::Meta);
    isolate->SetHostImportModuleDynamicallyCallback(spinon_modules::Import);
    if (!spinon_modules::Evaluate(context, runtime->modules[graph->entry].module.Get(isolate))) {
      return failure();
    }
    isolate->PerformMicrotaskCheckpoint();
    return !caught.HasCaught() || failure();
  }();
  FinishTaskDiagnostics(runtime);
  CollectDocumentAtSafePoint(runtime);
  return ok && runtime->error.empty() && !runtime->was_terminated ? 0 : -1;
}
