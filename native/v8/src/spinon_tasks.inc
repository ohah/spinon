// 소유 스레드만 호출한다. Rust 대기열에는 V8 핸들을 넘기지 않는다.
namespace {
constexpr size_t kMaxTimers = 1024;

void PerformanceNow(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *isolate = args.GetIsolate();
  if (!args.This()->StrictEquals(args.Data())) {
    isolate->ThrowException(v8::Exception::TypeError(
        v8::String::NewFromUtf8Literal(isolate, "performance.now 수신 객체가 다릅니다")));
    return;
  }
  const auto *runtime = static_cast<SpinonV8Runtime *>(isolate->GetData(0));
  const auto elapsed = TimerClock::now() - runtime->time_origin;
  const auto micros = std::chrono::duration_cast<std::chrono::microseconds>(elapsed).count();
  // 작업 기한과 같은 단조 시계를 쓰되 세션 원점부터 0.1ms 단위로만 노출한다.
  args.GetReturnValue().Set(static_cast<double>(micros / 100) / 10.0);
}

bool InstallPerformanceClock(SpinonV8Runtime *runtime, v8::Local<v8::Context> context) {
  auto *isolate = runtime->isolate;
  runtime->time_origin = TimerClock::now();
  auto target = v8::Object::New(isolate);
  auto name = v8::String::NewFromUtf8Literal(isolate, "now");
  v8::Local<v8::Function> now;
  if (!v8::Function::New(context, PerformanceNow, target, 0, v8::ConstructorBehavior::kThrow)
           .ToLocal(&now)) return false;
  now->SetName(name);
  return target->DefineOwnProperty(context, name, now, v8::None).FromMaybe(false) &&
         context->Global()->DefineOwnProperty(
             context, v8::String::NewFromUtf8Literal(isolate, "performance"), target,
             v8::DontEnum).FromMaybe(false);
}

bool InstallUserTiming(v8::Isolate *isolate, v8::Local<v8::Context> context) {
  constexpr char kSource[] =
#include "spinon_user_timing.inc"
  ;
  v8::TryCatch caught(isolate);
  v8::Local<v8::Script> script;
  return v8::Script::Compile(context, v8::String::NewFromUtf8Literal(isolate, kSource))
             .ToLocal(&script) &&
         !script->Run(context).IsEmpty();
}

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
  timer.internal = args.Data()->IsNull();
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
    auto found = runtime->timers.find(id);
    if (found != runtime->timers.end() && !found->second.internal) runtime->timers.erase(found);
  }
}

bool InstallAbortSignals(v8::Isolate *iso, v8::Local<v8::Context> context) {
  constexpr char kSource[] =
      "(function(schedule,isPromise,installNodes) {return ("
#include "spinon_abort_facade.inc"
      ")(schedule,"
#include "spinon_error_events.inc"
      ",isPromise,installNodes,"
#include "spinon_input_events.inc"
      ");})";
  v8::TryCatch caught(iso);
  v8::Local<v8::Script> script;
  v8::Local<v8::Value> setup;
  v8::Local<v8::Function> schedule;
  if (!v8::Script::Compile(context, v8::String::NewFromUtf8Literal(iso, kSource)).ToLocal(&script) ||
      !script->Run(context).ToLocal(&setup) || !setup->IsFunction() ||
      !v8::Function::New(context, RegisterTimer, v8::Null(iso), 2, v8::ConstructorBehavior::kThrow)
           .ToLocal(&schedule)) return false;
  v8::Local<v8::Function> is_promise;
  auto check = [](const v8::FunctionCallbackInfo<v8::Value> &args) {
    args.GetReturnValue().Set(args[0]->IsPromise());
  };
  if (!v8::Function::New(context, check).ToLocal(&is_promise)) return false;
  auto *runtime = static_cast<SpinonV8Runtime *>(iso->GetData(0));
  if (runtime->install_dom_events.IsEmpty()) return false;
  v8::Local<v8::Value> args[] = {schedule, is_promise, runtime->install_dom_events.Get(iso)};
  v8::Local<v8::Value> result;
  if (!setup.As<v8::Function>()->Call(context, context->Global(), 3, args).ToLocal(&result) ||
      !result->IsArray()) return false;
  auto hooks = result.As<v8::Array>();
  v8::Local<v8::Value> notify, activate, transition;
  if (!hooks->Get(context, 0).ToLocal(&notify) || !notify->IsFunction() ||
      !hooks->Get(context, 1).ToLocal(&activate) || !activate->IsFunction() ||
      !hooks->Get(context, 2).ToLocal(&transition) || !transition->IsFunction()) return false;
  runtime->install_dom_events.Reset();
  runtime->activate_control.Reset(iso, activate.As<v8::Function>());
  runtime->send_transition.Reset(iso, transition.As<v8::Function>());
  runtime->diagnostics.notify.Reset(iso, notify.As<v8::Function>());
  return true;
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
    } else if (ReportTaskError(runtime, caught) && runtime->error.empty()) {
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
                           InstallPerformanceClock(runtime, context) &&
                           InstallUserTiming(isolate, context) &&
                           InstallTaskDiagnostics(isolate, context) &&
                           InstallAbortSignals(isolate, context) &&
                           InstallPlatformRandom(isolate, context);
  return runtime->tasks_enabled ? 0 : -1;
}

extern "C" int64_t spinon_v8_runtime_timer_delay_us(SpinonV8Runtime *runtime) {
  if (!runtime || runtime->document_collection_poisoned) return INT64_MAX;
  const auto &events = runtime->diagnostics.events;
#ifdef SPINON_CLI_INSPECTOR
  const auto limit = runtime->inspector->Delay();
#else
  constexpr auto limit = INT64_MAX;
#endif
  if (runtime->timers.empty() && events.empty()) return limit;
  auto due = runtime->timers.empty() ? events.front().due : NextTimer(runtime)->second.due;
  if (!events.empty()) due = std::min(due, events.front().due);
  return std::min<int64_t>(limit,
      std::chrono::ceil<std::chrono::microseconds>(due - TimerClock::now()).count());
}

extern "C" int32_t spinon_v8_runtime_run_timer(SpinonV8Runtime *runtime) {
  if (!runtime || !runtime->tasks_enabled || runtime->document_collection_poisoned)
    return -1;
#ifdef SPINON_CLI_INSPECTOR
  // 명령이 앱 타이머를 등록·해제할 수 있으므로 반복자를 얻기 전에 처리한다.
  if (runtime->inspector->Delay() <= 0) {
    runtime->error.clear();
    runtime->was_terminated = false;
    v8::Isolate::Scope entered(runtime->isolate);
    {
      v8::HandleScope scope(runtime->isolate);
      v8::Context::Scope context_scope(runtime->context.Get(runtime->isolate));
      runtime->inspector->Poll();
      runtime->isolate->PerformMicrotaskCheckpoint();
    }
    FinishTaskDiagnostics(runtime);
    CollectDocumentAtSafePoint(runtime);
    if (runtime->was_terminated || !runtime->error.empty()) return -1;
  }
#endif
  auto next = NextTimer(runtime);
  const auto &events = runtime->diagnostics.events;
  const bool notify = !events.empty() &&
      (next == runtime->timers.end() || events.front().due < next->second.due);
  if (!notify && (next == runtime->timers.end() || next->second.due > TimerClock::now()))
    return 1;
  runtime->error.clear();
  runtime->was_terminated = false;
  auto *isolate = runtime->isolate;
  v8::Isolate::Scope isolate_scope(isolate);
  bool failed = false;
  if (notify) {
#ifdef SPINON_CLI_INSPECTOR
    if (events.front().due > TimerClock::now()) return 1;
#endif
    v8::HandleScope scope(isolate);
    auto context = runtime->context.Get(isolate);
    v8::Context::Scope context_scope(context);
    DeliverRejection(runtime, context);
    if (!runtime->was_terminated) isolate->PerformMicrotaskCheckpoint();
  } else {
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
        runtime->was_terminated = caught.HasTerminated();
        failed = runtime->was_terminated || ReportTaskError(runtime, caught);
        if (runtime->was_terminated) {
          runtime->error = "타이머 실행 중단";
        } else if (failed) {
          runtime->error = ExceptionText(isolate, caught);
          if (runtime->error.empty()) runtime->error = "타이머가 빈 예외를 던졌습니다";
        }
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
