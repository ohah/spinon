// 런타임당 개발 앱 진입 번들 하나만 추적한다. 다른 스크립트의 좌표는 섞지 않는다.
namespace spinon_preview {
void Console(SpinonV8Runtime *runtime, const char *level, int count) {
  if (!runtime->preview_script || runtime->preview_calls >= 100) return;
  auto *isolate = runtime->isolate;
  auto stack = v8::StackTrace::CurrentStackTrace(isolate, 1);
  if (stack.IsEmpty() || !stack->GetFrameCount()) return;
  auto frame = stack->GetFrame(isolate, 0);
  if (frame->GetScriptId() != runtime->preview_script) return;
  ++runtime->preview_calls;
  Write(level, count, frame->GetLineNumber(), frame->GetColumn());
}

void Exception(v8::Isolate *isolate, v8::TryCatch &caught) {
  auto *runtime = static_cast<SpinonV8Runtime *>(isolate->GetData(0));
  if (!runtime || !runtime->preview_script || runtime->preview_failed ||
      !caught.HasCaught() || caught.HasTerminated()) return;
  runtime->preview_failed = true;
  auto stack = v8::Exception::GetStackTrace(caught.Exception());
  if (!stack.IsEmpty() && stack->GetFrameCount()) {
    auto frame = stack->GetFrame(isolate, 0);
    if (frame->GetScriptId() == runtime->preview_script) {
      Write("exception", 0, frame->GetLineNumber(), frame->GetColumn());
      return;
    }
  }
  auto message = caught.Message();
  if (!message.IsEmpty() && message->GetScriptOrigin().ScriptId() == runtime->preview_script) {
    auto context = isolate->GetCurrentContext();
    Write("exception", 0, message->GetLineNumber(context).FromMaybe(0),
          message->GetStartColumn(context).FromMaybe(-1) + 1);
  } else {
    Write("exception", 0, 0, 0);
  }
}
}  // spinon_preview
