// 프레임 시각과 콜백 저장소는 세션의 V8 소유 스레드에서만 접근한다.
namespace {
constexpr size_t kFrameCallbackLimit = 1024;

// 관찰 중이라는 사실만으로 다음 프레임을 요청하지 않는다.
void ObserveLayout(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *runtime = static_cast<SpinonV8Runtime *>(args.GetIsolate()->GetData(0));
  runtime->observing_layout = args[0]->IsTrue();
  runtime->observation_requested = runtime->observing_layout &&
      (runtime->observation_requested || args[1]->IsTrue());
}

void RequestFrame(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *isolate = args.GetIsolate();
  auto *runtime = static_cast<SpinonV8Runtime *>(isolate->GetData(0));
  if (!args[0]->IsFunction()) {
    isolate->ThrowException(v8::Exception::TypeError(
        v8::String::NewFromUtf8Literal(isolate, "프레임 콜백은 함수여야 합니다")));
    return;
  }
  if (runtime->frame_callbacks.size() >= kFrameCallbackLimit ||
      runtime->last_frame_handle == UINT32_MAX) {
    isolate->ThrowException(v8::Exception::RangeError(
        v8::String::NewFromUtf8Literal(isolate, "프레임 요청 한도 초과")));
    return;
  }
  const uint32_t handle = ++runtime->last_frame_handle;
  runtime->frame_callbacks[handle].Reset(isolate, args[0].As<v8::Function>());
  args.GetReturnValue().Set(handle);
}

void CancelFrame(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *isolate = args.GetIsolate();
  if (args.Length() == 0) {
    isolate->ThrowException(v8::Exception::TypeError(
        v8::String::NewFromUtf8Literal(isolate, "프레임 요청 번호가 필요합니다")));
    return;
  }
  auto *runtime = static_cast<SpinonV8Runtime *>(isolate->GetData(0));
  uint32_t id;
  if (args[0]->Uint32Value(isolate->GetCurrentContext()).To(&id))
    runtime->frame_callbacks.erase(id);
}

double FrameTimestamp(SpinonV8Runtime *runtime, uint64_t age_us) {
  const auto elapsed = std::chrono::duration_cast<std::chrono::microseconds>(
      TimerClock::now() - runtime->time_origin).count();
  const auto now_us = static_cast<uint64_t>(std::max<int64_t>(elapsed, 0));
  const auto time = now_us - std::min(now_us, age_us);
  runtime->frame_time_us = std::max(runtime->frame_time_us, time);
  return static_cast<double>(runtime->frame_time_us / 100) / 10.0;
}
}  // namespace

extern "C" int32_t spinon_v8_runtime_enable_frames(SpinonV8Runtime *runtime) {
  if (!runtime || !runtime->tasks_enabled || runtime->frames_enabled) return -1;
  auto *isolate = runtime->isolate;
  v8::Isolate::Scope entered(isolate);
  v8::HandleScope scope(isolate);
  auto context = runtime->context.Get(isolate);
  v8::Context::Scope current(context);
  auto define = [&](const char *name, v8::FunctionCallback callback) {
    v8::Local<v8::String> key;
    v8::Local<v8::Function> function;
    if (!v8::String::NewFromUtf8(isolate, name).ToLocal(&key) ||
        !v8::Function::New(context, callback, {}, 1, v8::ConstructorBehavior::kThrow)
            .ToLocal(&function)) return false;
    function->SetName(key);
    return context->Global()->DefineOwnProperty(context, key, function, v8::DontEnum)
        .FromMaybe(false);
  };
  v8::Local<v8::Function> signal, schedule;
  if (runtime->layout_observers.IsEmpty() ||
      !v8::Function::New(context, ObserveLayout).ToLocal(&signal) ||
      !v8::Function::New(context, RegisterTimer, v8::Null(isolate), 2,
                         v8::ConstructorBehavior::kThrow).ToLocal(&schedule)) return -1;
  auto install = runtime->layout_observers.Get(isolate);
  v8::Local<v8::Value> args[] = {signal, schedule};
  v8::Local<v8::Value> collect;
  if (!install->Call(context, v8::Undefined(isolate), 2, args).ToLocal(&collect) ||
      !collect->IsFunction()) return -1;
  runtime->layout_observers.Reset(isolate, collect.As<v8::Function>());
  runtime->frames_enabled = define("requestAnimationFrame", RequestFrame) &&
                            define("cancelAnimationFrame", CancelFrame);
  return runtime->frames_enabled ? 0 : -1;
}

extern "C" int32_t spinon_v8_runtime_has_frames(SpinonV8Runtime *runtime) {
  return runtime && runtime->frames_enabled &&
         (runtime->observation_requested || !runtime->waiting_modules.empty() ||
          !runtime->frame_callbacks.empty());
}

extern "C" int32_t spinon_v8_runtime_observes_layout(SpinonV8Runtime *runtime) {
  return runtime && runtime->frames_enabled && runtime->observing_layout;
}

extern "C" int32_t spinon_v8_runtime_run_frame(SpinonV8Runtime *runtime, uint64_t age_us) {
  if (!runtime || !runtime->frames_enabled || runtime->document_collection_poisoned) return -1;
  if (runtime->frame_callbacks.empty() && !runtime->observing_layout &&
      runtime->waiting_modules.empty()) return 1;
  auto *isolate = runtime->isolate;
  v8::Isolate::Scope entered(isolate);
  runtime->error.clear();
  runtime->was_terminated = false;
  {
    v8::HandleScope scope(isolate);
    auto context = runtime->context.Get(isolate);
    v8::Context::Scope current(context);
    v8::Local<v8::Value> arguments[] = {v8::Number::New(isolate, FrameTimestamp(runtime, age_us))};
    // 시작 시 등록된 번호만 순회한다. 실행 직전 등록 여부를 다시 확인한다.
    std::vector<uint32_t> ids;
    ids.reserve(runtime->frame_callbacks.size());
    for (const auto &entry : runtime->frame_callbacks) ids.push_back(entry.first);
    if (!runtime->waiting_modules.empty()) {
      if (!spinon_modules::ResumeStyles(runtime, context)) {
        runtime->was_terminated = isolate->IsExecutionTerminating();
        runtime->error = "지연 모듈의 실행 재개 실패";
      } else {
        isolate->PerformMicrotaskCheckpoint();
      }
    }
    for (const uint32_t id : ids) {
      if (runtime->was_terminated) break;
      auto found = runtime->frame_callbacks.find(id);
      if (found == runtime->frame_callbacks.end()) continue;
      v8::HandleScope inner(isolate);
      auto callback = found->second.Get(isolate);
      runtime->frame_callbacks.erase(found);
      {
        v8::TryCatch error(isolate);
        if (callback->Call(context, v8::Undefined(isolate), 1, arguments).IsEmpty()) {
          if (error.HasTerminated()) {
            runtime->was_terminated = true;
            runtime->error = "프레임 콜백 실행 중단";
          } else if (ReportTaskError(runtime, error) && runtime->error.empty()) {
            runtime->error = ExceptionText(isolate, error);
            if (runtime->error.empty()) runtime->error = "프레임 콜백의 빈 예외";
          }
        }
      }
      if (!runtime->was_terminated) isolate->PerformMicrotaskCheckpoint();
      if (runtime->was_terminated) break;
    }
    // 프레임 콜백과 해당 마이크로태스크가 끝난 뒤에만 제출 장면을 읽는다.
    if (!runtime->was_terminated && runtime->observing_layout) {
      runtime->observation_requested = false;
      auto collect = runtime->layout_observers.Get(isolate);
      {
        v8::TryCatch error(isolate);
        if (collect->Call(context, v8::Undefined(isolate), 1, arguments).IsEmpty()) {
          if (error.HasTerminated()) {
            runtime->was_terminated = true;
            runtime->error = "레이아웃 관찰 중단";
          } else if (ReportTaskError(runtime, error) && runtime->error.empty()) {
            runtime->error = ExceptionText(isolate, error);
            if (runtime->error.empty()) runtime->error = "레이아웃 관찰의 빈 예외";
          }
        }
      }
      if (!runtime->was_terminated) isolate->PerformMicrotaskCheckpoint();
    }
  }
  FinishTaskDiagnostics(runtime);
  CollectDocumentAtSafePoint(runtime);
  return runtime->error.empty() && !runtime->was_terminated ? 0 : -1;
}
