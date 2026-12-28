// 단일 앱 스크립트 또는 이번 문서 그래프의 모듈만 관찰한다.
namespace spinon_preview {
bool Active(SpinonV8Runtime *runtime) {
#ifdef SPINON_EMBEDDED_GRAPH
  return !runtime->preview_modules.empty();
#else
  return runtime->preview_script != 0;
#endif
}

bool Position(SpinonV8Runtime *runtime, int script, const char *level, int count, int line, int column) {
#ifdef SPINON_EMBEDDED_GRAPH
  auto module = runtime->preview_modules.find(script);
  if (module == runtime->preview_modules.end()) return false;
  Write(level, count, line, column, static_cast<int>(module->second));
#else
  if (script != runtime->preview_script) return false;
  Write(level, count, line, column);
#endif
  return true;
}

void Console(SpinonV8Runtime *runtime, const char *level, int count) {
  if (!Active(runtime) || runtime->preview_calls >= 100) return;
  auto *isolate = runtime->isolate;
  auto stack = v8::StackTrace::CurrentStackTrace(isolate, 1);
  if (stack.IsEmpty() || !stack->GetFrameCount()) return;
  auto frame = stack->GetFrame(isolate, 0);
  if (Position(runtime, frame->GetScriptId(), level, count, frame->GetLineNumber(), frame->GetColumn())) {
    ++runtime->preview_calls;
  }
}

void Exception(v8::Isolate *isolate, v8::TryCatch &caught) {
  auto *runtime = static_cast<SpinonV8Runtime *>(isolate->GetData(0));
  if (!runtime || !Active(runtime) || runtime->preview_failed ||
      !caught.HasCaught() || caught.HasTerminated()) return;
  runtime->preview_failed = true;
  auto stack = v8::Exception::GetStackTrace(caught.Exception());
  if (!stack.IsEmpty() && stack->GetFrameCount()) {
    auto frame = stack->GetFrame(isolate, 0);
    if (Position(runtime, frame->GetScriptId(), "exception", 0,
                 frame->GetLineNumber(), frame->GetColumn())) return;
  }
  auto message = caught.Message();
  if (!message.IsEmpty()) {
    auto context = isolate->GetCurrentContext();
    if (Position(runtime, message->GetScriptOrigin().ScriptId(), "exception", 0,
                 message->GetLineNumber(context).FromMaybe(0),
                 message->GetStartColumn(context).FromMaybe(-1) + 1)) return;
  }
  Write("exception", 0, 0, 0);
}
}  // spinon_preview
