// Isolate 소유자가 작업 경계에서만 집계한다. 앱 인수와 거절 사유는 복사하지 않는다.
namespace {
constexpr size_t kMaxRejectionCandidates = 64;
constexpr size_t kMaxConsoleRecords = 16;
constexpr const char *kConsoleLevels[] = {"debug", "log", "info", "warn", "error"};

void IncrementDiagnostic(uint64_t &count) {
  if (count != UINT64_MAX) ++count;
}

void TrackRejection(v8::PromiseRejectMessage message) {
  if (message.GetEvent() != v8::kPromiseRejectWithNoHandler) return;
  auto *isolate = v8::Isolate::GetCurrent();
  auto &diagnostics = static_cast<SpinonV8Runtime *>(isolate->GetData(0))->diagnostics;
  if (diagnostics.pending.size() == kMaxRejectionCandidates) {
    IncrementDiagnostic(diagnostics.untracked);
    return;
  }
  diagnostics.pending.emplace_back(isolate, message.GetPromise());
}

void FinishTaskDiagnostics(SpinonV8Runtime *runtime) {
  auto &diagnostics = runtime->diagnostics;
  if (diagnostics.pending.empty()) return;
  v8::HandleScope scope(runtime->isolate);
  for (const auto &candidate : diagnostics.pending) {
    // 같은 작업의 마이크로태스크가 뒤늦게 붙인 처리기도 인정한다.
    if (runtime->was_terminated) {
      IncrementDiagnostic(diagnostics.untracked);
    } else if (!candidate.Get(runtime->isolate)->HasHandler()) {
      IncrementDiagnostic(diagnostics.rejected);
    }
  }
  diagnostics.pending.clear();
}

void RecordConsoleCall(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *runtime = static_cast<SpinonV8Runtime *>(args.GetIsolate()->GetData(0));
  auto &diagnostics = runtime->diagnostics;
#ifdef SPINON_CLI_PREVIEW
  spinon_preview::Console(runtime, kConsoleLevels[args.Data().As<v8::Uint32>()->Value()], args.Length());
#endif
  if (diagnostics.calls == kMaxConsoleRecords) {
    IncrementDiagnostic(diagnostics.console_dropped);
    return;
  }
  if (diagnostics.calls++) diagnostics.console.push_back(',');
  diagnostics.console += kConsoleLevels[args.Data().As<v8::Uint32>()->Value()];
  diagnostics.console.push_back(':');
  diagnostics.console += std::to_string(args.Length());
}

bool InstallTaskDiagnostics(v8::Isolate *isolate, v8::Local<v8::Context> context) {
  auto name = v8::String::NewFromUtf8Literal(isolate, "console");
  v8::Local<v8::Value> value;
  if (!context->Global()->Get(context, name).ToLocal(&value)) return false;
  auto target = value->IsObject() ? value.As<v8::Object>() : v8::Object::New(isolate);
  uint32_t index = 0;
  for (const auto *level : kConsoleLevels) {
    v8::Local<v8::String> key;
    v8::Local<v8::Function> method;
    auto data = v8::Integer::NewFromUnsigned(isolate, index++);
    if (!v8::String::NewFromUtf8(isolate, level).ToLocal(&key) ||
        !v8::Function::New(context, RecordConsoleCall, data, 0, v8::ConstructorBehavior::kThrow)
             .ToLocal(&method) ||
        !target->DefineOwnProperty(context, key, method, v8::None).FromMaybe(false))
      return false;
    method->SetName(key);
  }
  if (!value->IsObject() &&
      !context->Global()->DefineOwnProperty(context, name, target, v8::DontEnum).FromMaybe(false))
    return false;
  isolate->SetPromiseRejectCallback(TrackRejection);
  return true;
}
}  // namespace

extern "C" const char *spinon_v8_runtime_take_diagnostics(SpinonV8Runtime *runtime) {
  if (!runtime) return nullptr;
  auto &d = runtime->diagnostics;
  if (!d.calls && !d.rejected && !d.untracked) return nullptr;
  auto &text = runtime->last_diagnostics;
  text = " task_console=";
  text += d.calls ? d.console : "none";
  text += " rejected=" + std::to_string(d.rejected) +
          " untracked=" + std::to_string(d.untracked) +
          " console_dropped=" + std::to_string(d.console_dropped);
  d.console.clear();
  d.calls = d.rejected = d.untracked = d.console_dropped = 0;
  return text.c_str();
}
