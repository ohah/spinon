// 소유 스레드만 호출한다. Rust 대기열에는 V8 핸들을 넘기지 않는다.
namespace {
constexpr size_t kMaxTimers = 1024;

void RegisterTimer(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *isolate = args.GetIsolate();
  auto *runtime = static_cast<SpinonV8Runtime *>(isolate->GetData(0));
  if (!args[0]->IsFunction()) {
    isolate->ThrowException(v8::Exception::TypeError(
        v8::String::NewFromUtf8Literal(isolate, "타이머 콜백은 함수여야 합니다")));
    return;
  }
  int32_t delay = 0;
  if (args.Length() > 1 &&
      !args[1]->Int32Value(isolate->GetCurrentContext()).To(&delay)) return;
  // 지연값 변환 중 사용자 코드가 다른 타이머를 만들 수 있다.
  if (runtime->timers.size() >= kMaxTimers ||
      runtime->last_timer_id == INT32_MAX) {
    isolate->ThrowException(v8::Exception::RangeError(
        v8::String::NewFromUtf8Literal(isolate, "타이머 등록 한도 초과")));
    return;
  }
  const auto id = ++runtime->last_timer_id;
  const bool repeat = args.Data()->IsTrue();
  auto &timer = runtime->timers[id];
  timer.callback.Reset(isolate, args[0].As<v8::Function>());
  for (int i = 2; i < args.Length(); ++i) {
    timer.arguments.emplace_back(isolate, args[i]);
  }
  timer.period = std::chrono::milliseconds(repeat ? std::max(1, delay) : 0);
  timer.due = TimerClock::now() +
              (repeat ? timer.period : std::chrono::milliseconds(std::max(0, delay)));
  args.GetReturnValue().Set(id);
}

void ClearTimer(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *isolate = args.GetIsolate();
  auto *runtime = static_cast<SpinonV8Runtime *>(isolate->GetData(0));
  int32_t id;
  if (args[0]->Int32Value(isolate->GetCurrentContext()).To(&id)) {
    runtime->timers.erase(id);
  }
}

void InvokeMicrotask(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *isolate = args.GetIsolate();
  auto *runtime = static_cast<SpinonV8Runtime *>(isolate->GetData(0));
  v8::TryCatch caught(isolate);
  if (args.Data().As<v8::Function>()
          ->Call(isolate->GetCurrentContext(), v8::Undefined(isolate), 0, nullptr)
          .IsEmpty()) {
    if (caught.HasTerminated()) {
      runtime->was_terminated = true;
    } else if (runtime->error.empty()) {
      runtime->error = "queueMicrotask: " + ExceptionText(isolate, caught);
    }
  }
}

void QueueMicrotask(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *isolate = args.GetIsolate();
  if (!args[0]->IsFunction()) {
    isolate->ThrowException(v8::Exception::TypeError(
        v8::String::NewFromUtf8Literal(isolate, "마이크로태스크는 함수여야 합니다")));
    return;
  }
  v8::Local<v8::Function> callback;
  if (v8::Function::New(isolate->GetCurrentContext(), InvokeMicrotask, args[0])
          .ToLocal(&callback)) {
    isolate->EnqueueMicrotask(callback);
  }
}

auto NextTimer(SpinonV8Runtime *runtime) {
  return std::min_element(runtime->timers.begin(), runtime->timers.end(),
                          [](const auto &a, const auto &b) {
                            return a.second.due < b.second.due;
                          });
}
}  // namespace

extern "C" int32_t spinon_v8_runtime_enable_tasks(SpinonV8Runtime *runtime) {
  if (!runtime || runtime->tasks_enabled) return -1;
  auto *isolate = runtime->isolate;
  v8::Isolate::Scope isolate_scope(isolate);
  v8::HandleScope scope(isolate);
  auto context = runtime->context.Get(isolate);
  v8::Context::Scope context_scope(context);
  auto install = [&](const char *name, v8::FunctionCallback callback, bool repeat) {
    v8::Local<v8::Function> function;
    v8::Local<v8::String> key;
    return v8::String::NewFromUtf8(isolate, name).ToLocal(&key) &&
           v8::Function::New(context, callback, v8::Boolean::New(isolate, repeat),
                             1, v8::ConstructorBehavior::kThrow).ToLocal(&function) &&
           context->Global()->DefineOwnProperty(context, key, function, v8::DontEnum)
               .FromMaybe(false);
  };
  runtime->tasks_enabled = install("setTimeout", RegisterTimer, false) &&
                           install("setInterval", RegisterTimer, true) &&
                           install("clearTimeout", ClearTimer, false) &&
                           install("clearInterval", ClearTimer, false) &&
                           install("queueMicrotask", QueueMicrotask, false) &&
                           InstallTaskDiagnostics(isolate, context);
  return runtime->tasks_enabled ? 0 : -1;
}

extern "C" int64_t spinon_v8_runtime_timer_delay_us(SpinonV8Runtime *runtime) {
  if (!runtime || runtime->document_collection_poisoned ||
      runtime->timers.empty()) return INT64_MAX;
  const auto due = NextTimer(runtime)->second.due;
  return std::chrono::ceil<std::chrono::microseconds>(due - TimerClock::now()).count();
}

extern "C" int32_t spinon_v8_runtime_run_timer(SpinonV8Runtime *runtime) {
  if (!runtime || !runtime->tasks_enabled || runtime->document_collection_poisoned)
    return -1;
  auto next = NextTimer(runtime);
  if (next == runtime->timers.end() || next->second.due > TimerClock::now())
    return 1;
  runtime->error.clear();
  runtime->was_terminated = false;
  auto *isolate = runtime->isolate;
  v8::Isolate::Scope isolate_scope(isolate);
  bool failed = false;
  {
    v8::HandleScope scope(isolate);
    auto context = runtime->context.Get(isolate);
    v8::Context::Scope context_scope(context);
    const auto id = next->first;
    auto callback = next->second.callback.Get(isolate);
    std::vector<v8::Local<v8::Value>> arguments;
    for (const auto &value : next->second.arguments) arguments.push_back(value.Get(isolate));
    // JS 진입 뒤에는 반복 타이머 자신도 해제될 수 있어 반복자를 다시 찾는다.
    if (next->second.period.count() == 0) runtime->timers.erase(next);
    {
      v8::TryCatch caught(isolate);
      if (callback->Call(context, context->Global(), static_cast<int>(arguments.size()),
                         arguments.data()).IsEmpty()) {
        failed = true;
        runtime->was_terminated = caught.HasTerminated();
        runtime->error = runtime->was_terminated ? "타이머 실행 중단"
                                                  : ExceptionText(isolate, caught);
        if (runtime->error.empty()) runtime->error = "타이머가 빈 예외를 던졌습니다";
      }
    }
    if (!runtime->was_terminated) isolate->PerformMicrotaskCheckpoint();
    auto repeat = runtime->timers.find(id);
    if (repeat != runtime->timers.end()) {
      if (runtime->was_terminated) runtime->timers.erase(repeat);
      else repeat->second.due = TimerClock::now() + repeat->second.period;
    }
  }
  FinishTaskDiagnostics(runtime);
  CollectDocumentAtSafePoint(runtime);
  return !failed && runtime->error.empty() && !runtime->was_terminated ? 0 : -1;
}
