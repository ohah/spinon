// Isolate 소유자가 작업 경계에서만 집계한다. 앱 인수와 거절 사유는 복사하지 않는다.
namespace {
constexpr size_t kMaxRejectionCandidates = 64;
constexpr size_t kMaxConsoleRecords = 16;
constexpr const char *kConsoleLevels[] = {"debug", "log", "info", "warn", "error"};

void IncrementDiagnostic(uint64_t &count) {
  if (count != UINT64_MAX) ++count;
}

constexpr size_t kMaxRejectionEvents = 128;

void QueueRejection(SpinonTaskDiagnostics &diagnostics, v8::Isolate *isolate,
                    v8::Local<v8::Promise> promise, bool handled) {
  if (diagnostics.events.size() == kMaxRejectionEvents) {
    IncrementDiagnostic(diagnostics.event_dropped);
    return;
  }
  diagnostics.events.push_back({TimerClock::now(), handled, {isolate, promise}});
}

void TrackRejection(v8::PromiseRejectMessage message) {
  auto *isolate = v8::Isolate::GetCurrent();
  auto &diagnostics = static_cast<SpinonV8Runtime *>(isolate->GetData(0))->diagnostics;
  if (message.GetEvent() == v8::kPromiseHandlerAddedAfterReject) {
    // JS에 진입하지 않는다. 통지된 뒤에도 처리기가 없었던 Promise만 대상이다.
    auto &weak = diagnostics.outstanding;
    for (auto it = weak.begin(); it != weak.end();) {
      if (it->IsEmpty()) {
        it = weak.erase(it);
      } else if (it->Get(isolate) == message.GetPromise()) {
        weak.erase(it);
        QueueRejection(diagnostics, isolate, message.GetPromise(), true);
        break;
      } else {
        ++it;
      }
    }
    return;
  }
  if (message.GetEvent() != v8::kPromiseRejectWithNoHandler) return;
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
      QueueRejection(diagnostics, runtime->isolate, candidate.Get(runtime->isolate), false);
    }
  }
  diagnostics.pending.clear();
}

// 취소되지 않은 예외는 기존 호출자 진단 경로로 전달한다.
bool ReportTaskError(SpinonV8Runtime *runtime, v8::TryCatch &error) {
  auto *iso = runtime->isolate;
  v8::HandleScope scope(iso);
  auto context = iso->GetCurrentContext();
  auto message = error.Message();
  auto empty = v8::String::Empty(iso);
  v8::Local<v8::Value> file = empty;
  int line = 0, column = 0;
  if (!message.IsEmpty()) {
    line = message->GetLineNumber(context).FromMaybe(0);
    column = message->GetStartColumn(context).FromMaybe(-1) + 1;
    auto resource = message->GetScriptResourceName();
    if (!resource.IsEmpty() && resource->IsString()) file = resource;
  }
  v8::Local<v8::Value> args[] = {
      v8::String::NewFromUtf8Literal(iso, "error"), error.Exception(),
      message.IsEmpty() ? empty : message->Get(), v8::Integer::New(iso, line),
      v8::Integer::New(iso, column), file};
  v8::TryCatch nested(iso);
  v8::Local<v8::Value> result;
  if (!runtime->diagnostics.notify.Get(iso)->Call(context, context->Global(), 6, args)
           .ToLocal(&result)) {
    runtime->was_terminated = nested.HasTerminated();
    return !runtime->was_terminated;
  }
  return !result->IsFalse();
}

void DeliverRejection(SpinonV8Runtime *runtime, v8::Local<v8::Context> context) {
  auto *iso = runtime->isolate;
  auto &d = runtime->diagnostics;
  auto promise = d.events.front().promise.Get(iso);
  const bool handled = d.events.front().handled;
  d.events.pop_front();
  if (!handled && promise->HasHandler()) return;
  auto name = handled ? v8::String::NewFromUtf8Literal(iso, "rejectionhandled")
                      : v8::String::NewFromUtf8Literal(iso, "unhandledrejection");
  v8::Local<v8::Value> args[] = {name, promise, promise->Result()};
  v8::TryCatch caught(iso);
  if (d.notify.Get(iso)->Call(context, context->Global(), 3, args).IsEmpty()) {
    runtime->was_terminated = caught.HasTerminated();
    if (!runtime->was_terminated) runtime->error = ExceptionText(iso, caught);
    return;
  }
  if (!handled && !promise->HasHandler()) {
    auto &weak = d.outstanding;
    if (weak.size() == kMaxRejectionEvents) {
      std::erase_if(weak, [](const auto &item) { return item.IsEmpty(); });
      if (weak.size() == kMaxRejectionEvents) {
        weak.pop_front();
        IncrementDiagnostic(d.event_dropped);
      }
    }
    weak.emplace_back(iso, promise);
    weak.back().SetWeak();
  }
}

void RecordConsoleCall(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *runtime = static_cast<SpinonV8Runtime *>(args.GetIsolate()->GetData(0));
  auto &diagnostics = runtime->diagnostics;
#ifdef SPINON_CLI_PREVIEW
  spinon_preview::Console(runtime, kConsoleLevels[args.Data().As<v8::Uint32>()->Value()], args.Length());
#endif
#ifdef SPINON_CLI_INSPECTOR
  auto *isolate = args.GetIsolate();
  auto original = runtime->original_console[args.Data().As<v8::Uint32>()->Value()].Get(isolate);
  std::vector<v8::Local<v8::Value>> values;
  for (int i = 0; i < args.Length(); ++i) values.push_back(args[i]);
  if (original->Call(isolate->GetCurrentContext(), args.This(), args.Length(), values.data()).IsEmpty()) return;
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
             .ToLocal(&method)) return false;
#ifdef SPINON_CLI_INSPECTOR
    v8::Local<v8::Value> original;
    if (!target->Get(context, key).ToLocal(&original) || !original->IsFunction()) return false;
    auto *runtime = static_cast<SpinonV8Runtime *>(isolate->GetData(0));
    runtime->original_console.emplace_back(isolate, original.As<v8::Function>());
#endif
    if (!target->DefineOwnProperty(context, key, method, v8::None).FromMaybe(false))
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
  if (!d.calls && !d.rejected && !d.untracked && !d.event_dropped) return nullptr;
  auto &text = runtime->last_diagnostics;
  text = " task_console=";
  text += d.calls ? d.console : "none";
  text += " rejected=" + std::to_string(d.rejected) +
          " untracked=" + std::to_string(d.untracked) +
          " console_dropped=" + std::to_string(d.console_dropped);
  if (d.event_dropped) text += " event_dropped=" + std::to_string(d.event_dropped);
  d.event_dropped = 0;
  d.console.clear();
  d.calls = d.rejected = d.untracked = d.console_dropped = 0;
  return text.c_str();
}
