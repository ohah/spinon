#include "spinon_v8.h"
#ifdef SPINON_NATIVE_MODULE
#include "spinon_module_worker.h"
#endif

#include <libplatform/libplatform.h>
#include <v8.h>
#include "spinon_body_pool.h"

#ifdef SPINON_CLI_PREVIEW
#include "preview_trace.h"
#include <string_view>
#endif

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstring>
#include <cstdlib>
#include <deque>
#include <limits>
#include <map>
#include <memory>
#include <mutex>
#include <new>
#include <string>
#include <utility>
#include <vector>
#ifdef SPINON_CLI_INSPECTOR
#include "preview_inspector.h"
#endif

#if defined(__ANDROID__)
#include <android/trace.h>
#include <sys/syscall.h>
#include <unistd.h>
#elif defined(__linux__)
#include <sys/syscall.h>
#include <unistd.h>
#elif defined(__APPLE__)
#include <pthread.h>
#endif

using TimerClock = std::chrono::steady_clock;
struct SpinonTimer {
  bool internal = false;
  TimerClock::time_point due;
  std::chrono::milliseconds period{};
  v8::Global<v8::Function> callback;
  std::vector<v8::Global<v8::Value>> arguments;
};

struct SpinonRejectionEvent {
  TimerClock::time_point due;
  bool handled;
  v8::Global<v8::Promise> promise;
};

struct SpinonTaskDiagnostics {
  v8::Global<v8::Function> notify;
  std::deque<SpinonRejectionEvent> events;
  std::deque<v8::Global<v8::Promise>> outstanding;
  std::vector<v8::Global<v8::Promise>> pending;
  std::string console;
  uint64_t calls = 0;
  uint64_t rejected = 0;
  uint64_t untracked = 0;
  uint64_t event_dropped = 0;
  uint64_t console_dropped = 0;
};

struct SpinonDecoder {
  SpinonV8Runtime *owner = nullptr;
  void *state = nullptr;
  v8::Global<v8::Function> handle;
  ~SpinonDecoder();
};

struct SpinonModuleRecord {
  v8::Global<v8::Module> module;
  v8::Global<v8::Data> origin;
  v8::Global<v8::String> url;
  std::map<std::u16string, size_t> eager;
  std::map<std::u16string, size_t> lazy;
};

#if defined(SPINON_ENABLE_S03_DOM_GC_FIXTURE) && SPINON_ENABLE_S03_DOM_GC_FIXTURE
#include "fixtures/collection_allocator.h"
#include "fixtures/collection_timing.h"
#endif

struct SpinonV8Runtime {
#ifdef SPINON_NATIVE_MODULE
  spinon_module::Worker extension;
#endif
  std::vector<SpinonModuleRecord> modules;
  SpinonModuleActivation activate_module = nullptr;
  std::vector<std::pair<uint32_t, v8::Global<v8::Promise::Resolver>>> waiting_modules;
  SpinonDecoderHost decoder_host{};
  SpinonUrlCallback url = nullptr;
  bool fetch_objects_enabled = false;
  SpinonBodyPool body_pool;
  void *settings_user = nullptr;
  SpinonSettingsSubmit settings_submit = nullptr;
  v8::Global<v8::Function> settings_reply;
  void *network_user = nullptr;
  SpinonNetworkStart network_start = nullptr;
  SpinonNetworkCancel network_cancel = nullptr;
  SpinonPngValidator png_validator = nullptr;
  v8::Global<v8::Function> network_reply;
  std::map<SpinonDecoder *, std::unique_ptr<SpinonDecoder>> decoders;
  SpinonTaskDiagnostics diagnostics;
  std::string last_diagnostics;
  std::map<int32_t, SpinonTimer> timers;
  int32_t last_timer_id = 0;
  bool tasks_enabled = false;
  bool frames_enabled = false;
  bool observing_layout = false;
  bool observation_requested = false;
  v8::Global<v8::Function> layout_observers;
  uint32_t last_frame_handle = 0;
  uint64_t frame_time_us = 0;
  std::map<uint32_t, v8::Global<v8::Function>> frame_callbacks;
  TimerClock::time_point time_origin;
  bool renderer_claimed = false;
  v8::Isolate *isolate = nullptr;
  v8::ArrayBuffer::Allocator *allocator = nullptr;
  v8::Global<v8::Context> context;
  v8::Global<v8::Function> event_handler;
  v8::Global<v8::Function> install_dom_events;
  v8::Global<v8::Function> install_dom_addresses;
  v8::Global<v8::Function> activate_control;
  v8::Global<v8::Function> send_transition;
  SpinonNodeCallback node_callback = nullptr;
  SpinonTextCallback text_callback = nullptr;
  SpinonDocumentCommitCallback document_commit_callback = nullptr;
  SpinonDocumentQueryCallback document_query_callback = nullptr;
  SpinonDocumentCollectCallback document_collect_callback = nullptr;
  void *user_data = nullptr;
  void *document_user_data = nullptr;
  std::map<int32_t, v8::Global<v8::Object>> node_wrappers;
  SpinonDocumentCollectionStats document_collection_stats{};
#if defined(SPINON_ENABLE_S03_DOM_GC_FIXTURE) && SPINON_ENABLE_S03_DOM_GC_FIXTURE
  bool request_collection_for_testing = false;
  bool reject_roots = false, reject_reclaimed = false;
  spinon_fixture::Ids wrapper_root_ids{spinon_fixture::IdAllocator(&reject_roots)};
  spinon_fixture::Ids reclaimed_node_ids{spinon_fixture::IdAllocator(&reject_reclaimed)};
#else
  std::vector<int32_t> wrapper_root_ids;
  std::vector<int32_t> reclaimed_node_ids;
#endif
  std::string error;
  // 회수가 메모리 부족으로 미뤄진 경우에도 원인을 저장할 때 할당하지 않는다.
  char collection_error[1024]{};
#ifdef SPINON_CLI_PREVIEW
#ifdef SPINON_CLI_INSPECTOR
  std::unique_ptr<spinon_preview::Inspector> inspector;
  std::vector<v8::Global<v8::Function>> original_console;
#endif
  int preview_script = 0;
#ifdef SPINON_EMBEDDED_GRAPH
  std::map<int, size_t> preview_modules;
#endif
  unsigned preview_calls = 0;
  bool preview_failed = false;
#endif
  bool was_terminated = false;
  bool document_commit_active = false;
  bool document_collection_poisoned = false;
};

#ifdef SPINON_CLI_PREVIEW
#include "preview_v8.inc"
#endif

namespace {
std::once_flag platform_once;
std::unique_ptr<v8::Platform> platform;

class ScopedSpinonTrace final {
 public:
  explicit ScopedSpinonTrace(const char *name) {
#if defined(__ANDROID__)
    ATrace_beginSection(name);
#else
    (void)name;
#endif
  }

  ~ScopedSpinonTrace() {
#if defined(__ANDROID__)
    ATrace_endSection();
#endif
  }

  ScopedSpinonTrace(const ScopedSpinonTrace &) = delete;
  ScopedSpinonTrace &operator=(const ScopedSpinonTrace &) = delete;
};

void InitializeV8() {
#if defined(SPINON_CLI_INSPECTOR) && defined(__ANDROID__)
  // 반복 프로파일에서 루프 실행 중 교체된 코드의 원래 함수명이 빠지는 것을 피한다.
  v8::V8::SetFlagsFromString("--no-use-osr");
#endif
  platform = v8::platform::NewDefaultPlatform();
  v8::V8::InitializePlatform(platform.get());
  v8::V8::Initialize();
}

void CreateNode(const v8::FunctionCallbackInfo<v8::Value> &args) {
  ScopedSpinonTrace trace("SpinonR05:node-callback");
  auto *runtime = static_cast<SpinonV8Runtime *>(args.GetIsolate()->GetData(0));
  if (args.Length() != 2 || !args[0]->IsInt32() || !args[1]->IsString()) {
    args.GetIsolate()->ThrowException(v8::String::NewFromUtf8Literal(
        args.GetIsolate(), "spinon.createNode(id, tag) requires an integer and a string"));
    return;
  }
  v8::String::Utf8Value tag(args.GetIsolate(), args[1]);
  if (runtime->node_callback) {
    runtime->node_callback(runtime->user_data,
                           args[0].As<v8::Int32>()->Value(), *tag ? *tag : "");
  }
}

void SetText(const v8::FunctionCallbackInfo<v8::Value> &args) {
  ScopedSpinonTrace trace("SpinonR05:text-callback");
  auto *runtime = static_cast<SpinonV8Runtime *>(args.GetIsolate()->GetData(0));
  if (args.Length() != 1 || !args[0]->IsString()) {
    args.GetIsolate()->ThrowException(v8::String::NewFromUtf8Literal(
        args.GetIsolate(), "spinon.setText(text) requires a string"));
    return;
  }
  v8::String::Utf8Value text(args.GetIsolate(), args[0]);
  if (runtime->text_callback) {
    runtime->text_callback(runtime->user_data, *text ? *text : "");
  }
}

struct OwnedDocumentOperation {
  SpinonDocumentOperation raw{};
  std::vector<uint16_t> namespace_utf16;
  std::vector<uint16_t> name_utf16;
  std::vector<uint16_t> value_utf16;
};

constexpr size_t kMaximumDocumentOperations = 256;
constexpr size_t kMaximumBatchStringUnits = 1'048'576;
constexpr int kMaximumNameUnits = 1024;
constexpr int kMaximumValueUnits = 1'048'576;
constexpr int kMaximumOperationTypeUnits = 32;
constexpr char16_t kHtmlNamespace[] = u"http://www.w3.org/1999/xhtml";
constexpr char kDomFacadeSource[] =
#include "spinon_dom_facade.inc"
    ;

template <typename T, typename Allocator>
uint64_t VectorPayloadBytes(const std::vector<T, Allocator> &values) {
  const size_t capacity = values.capacity();
  const uint64_t max_bytes = std::numeric_limits<uint64_t>::max();
  if (capacity > max_bytes / sizeof(T)) return max_bytes;
  return static_cast<uint64_t>(capacity) * sizeof(T);
}

class ScopedBoolean {
 public:
  explicit ScopedBoolean(bool *value) : value_(value) { *value_ = true; }
  ~ScopedBoolean() { *value_ = false; }
  ScopedBoolean(const ScopedBoolean &) = delete;
  ScopedBoolean &operator=(const ScopedBoolean &) = delete;

 private:
  bool *value_;
};

bool ReadProperty(v8::Isolate *isolate, v8::Local<v8::Context> context,
                  v8::Local<v8::Object> object,
                  const char *name, v8::Local<v8::Value> *value) {
  v8::Local<v8::String> key = v8::String::NewFromUtf8(
                                  isolate, name, v8::NewStringType::kNormal)
                                  .ToLocalChecked();
  return object->Get(context, key).ToLocal(value);
}

bool ReadRequiredInt32(v8::Isolate *isolate, v8::Local<v8::Context> context,
                       v8::Local<v8::Object> object, const char *name,
                       int32_t *result) {
  v8::Local<v8::Value> value;
  if (!ReadProperty(isolate, context, object, name, &value) || !value->IsInt32())
    return false;
  *result = value.As<v8::Int32>()->Value();
  return true;
}

bool ReadRequiredString(v8::Isolate *isolate, v8::Local<v8::Context> context,
                        v8::Local<v8::Object> object, const char *name,
                        int maximum_units, std::vector<uint16_t> *result) {
  v8::Local<v8::Value> value;
  if (!ReadProperty(isolate, context, object, name, &value) ||
      !value->IsString())
    return false;
  v8::Local<v8::String> string = value.As<v8::String>();
  const int length = string->Length();
  if (length < 0 || length > maximum_units) return false;
  result->resize(static_cast<size_t>(length));
  if (length > 0) {
    string->Write(isolate, 0, static_cast<uint32_t>(length), result->data());
  }
  return true;
}

bool ReadOptionalNamespace(v8::Isolate *isolate,
                           v8::Local<v8::Context> context,
                           v8::Local<v8::Object> object,
                           std::vector<uint16_t> *result) {
  v8::Local<v8::Value> value;
  if (!ReadProperty(isolate, context, object, "namespace", &value))
    return false;
  if (value->IsUndefined()) {
    result->reserve(sizeof(kHtmlNamespace) / sizeof(kHtmlNamespace[0]) - 1);
    for (size_t index = 0;
         index < sizeof(kHtmlNamespace) / sizeof(kHtmlNamespace[0]) - 1;
         ++index) {
      result->push_back(static_cast<uint16_t>(kHtmlNamespace[index]));
    }
    return true;
  }
  if (!value->IsString()) return false;
  v8::Local<v8::String> string = value.As<v8::String>();
  const int length = string->Length();
  if (length < 0 || length > kMaximumNameUnits) return false;
  result->resize(static_cast<size_t>(length));
  if (length > 0) {
    string->Write(isolate, 0, static_cast<uint32_t>(length), result->data());
  }
  return true;
}

bool ReadOperationType(v8::Isolate *isolate, v8::Local<v8::Context> context,
                       v8::Local<v8::Object> object, std::string *result) {
  v8::Local<v8::Value> value;
  if (!ReadProperty(isolate, context, object, "type", &value) ||
      !value->IsString())
    return false;
  if (value.As<v8::String>()->Length() > kMaximumOperationTypeUnits)
    return false;
  v8::String::Utf8Value text(isolate, value);
  if (*text == nullptr) return false;
  result->assign(*text, static_cast<size_t>(text.length()));
  return true;
}

bool ParseDocumentOperation(v8::Isolate *isolate,
                            v8::Local<v8::Context> context,
                            v8::Local<v8::Value> value,
                            OwnedDocumentOperation *operation) {
  if (!value->IsObject() || value->IsNull() || value->IsArray()) return false;
  v8::Local<v8::Object> object = value.As<v8::Object>();
  std::string type;
  if (!ReadOperationType(isolate, context, object, &type)) return false;

  if (type == "createElement") {
    operation->raw.kind = 1;
    if (!ReadRequiredInt32(isolate, context, object, "id", &operation->raw.node_id) ||
        !ReadRequiredString(isolate, context, object, "name", kMaximumNameUnits,
                            &operation->name_utf16) ||
        !ReadOptionalNamespace(isolate, context, object,
                               &operation->namespace_utf16)) {
      return false;
    }
  } else if (type == "createText") {
    operation->raw.kind = 2;
    if (!ReadRequiredInt32(isolate, context, object, "id", &operation->raw.node_id) ||
        !ReadRequiredString(isolate, context, object, "data", kMaximumValueUnits,
                            &operation->value_utf16)) {
      return false;
    }
  } else if (type == "append") {
    operation->raw.kind = 3;
    if (!ReadRequiredInt32(isolate, context, object, "parent", &operation->raw.parent_id) ||
        !ReadRequiredInt32(isolate, context, object, "node", &operation->raw.node_id)) {
      return false;
    }
  } else if (type == "insertBefore") {
    operation->raw.kind = 4;
    if (!ReadRequiredInt32(isolate, context, object, "parent", &operation->raw.parent_id) ||
        !ReadRequiredInt32(isolate, context, object, "node", &operation->raw.node_id) ||
        !ReadRequiredInt32(isolate, context, object, "before", &operation->raw.before_id)) {
      return false;
    }
  } else if (type == "remove") {
    operation->raw.kind = 5;
    if (!ReadRequiredInt32(isolate, context, object, "parent", &operation->raw.parent_id) ||
        !ReadRequiredInt32(isolate, context, object, "node", &operation->raw.node_id)) {
      return false;
    }
  } else if (type == "setText") {
    operation->raw.kind = 6;
    if (!ReadRequiredInt32(isolate, context, object, "node", &operation->raw.node_id) ||
        !ReadRequiredString(isolate, context, object, "data", kMaximumValueUnits,
                            &operation->value_utf16)) {
      return false;
    }
  } else if (type == "setAttribute") {
    operation->raw.kind = 7;
    if (!ReadRequiredInt32(isolate, context, object, "node", &operation->raw.node_id) ||
        !ReadRequiredString(isolate, context, object, "name", kMaximumNameUnits,
                            &operation->name_utf16) ||
        !ReadRequiredString(isolate, context, object, "value", kMaximumValueUnits,
                            &operation->value_utf16)) {
      return false;
    }
  } else if (type == "adoptStyleSheets") {
    operation->raw.kind = 11;
    if (!ReadRequiredString(isolate, context, object, "sheets", kMaximumValueUnits,
                            &operation->value_utf16)) {
      return false;
    }
  } else if (type == "setSheetMedia") {
    operation->raw.kind = 12;
    if (!ReadRequiredInt32(isolate, context, object, "node", &operation->raw.node_id) ||
        !ReadRequiredString(isolate, context, object, "token", 20, &operation->name_utf16) ||
        !ReadRequiredString(isolate, context, object, "media", kMaximumValueUnits, &operation->value_utf16)) {
      return false;
    }
  } else if (type == "setSheetRules") {
    operation->raw.kind = 10;
    if (!ReadRequiredInt32(isolate, context, object, "node", &operation->raw.node_id) ||
        !ReadRequiredInt32(isolate, context, object, "disabled", &operation->raw.parent_id) ||
        !ReadRequiredInt32(isolate, context, object, "edited", &operation->raw.before_id) ||
        !ReadRequiredString(isolate, context, object, "token", 20, &operation->name_utf16) ||
        !ReadRequiredString(isolate, context, object, "css", kMaximumValueUnits, &operation->value_utf16)) {
      return false;
    }
  } else if (type == "setCustomValidity") {
    operation->raw.kind = 14;
    if (!ReadRequiredInt32(isolate, context, object, "node", &operation->raw.node_id) ||
        !ReadRequiredString(isolate, context, object, "message", kMaximumValueUnits,
                            &operation->value_utf16)) {
      return false;
    }
  } else if (type == "preserveInputValue") {
    operation->raw.kind = 15;
    if (!ReadRequiredInt32(isolate, context, object, "node", &operation->raw.node_id) ||
        !ReadRequiredString(isolate, context, object, "value", kMaximumValueUnits,
                            &operation->value_utf16)) {
      return false;
    }
  } else if (type == "setInputValue") {
    operation->raw.kind = 13;
    if (!ReadRequiredInt32(isolate, context, object, "node", &operation->raw.node_id) ||
        !ReadRequiredInt32(isolate, context, object, "start", &operation->raw.parent_id) ||
        !ReadRequiredInt32(isolate, context, object, "end", &operation->raw.before_id) ||
        !ReadRequiredString(isolate, context, object, "value", kMaximumValueUnits,
                            &operation->value_utf16)) {
      return false;
    }
  } else if (type == "setSelectionRange") {
    operation->raw.kind = 9;
    if (!ReadRequiredInt32(isolate, context, object, "node", &operation->raw.node_id) ||
        !ReadRequiredInt32(isolate, context, object, "start", &operation->raw.parent_id) ||
        !ReadRequiredInt32(isolate, context, object, "end", &operation->raw.before_id) ||
        !ReadRequiredString(isolate, context, object, "direction", 8,
                            &operation->name_utf16)) {
      return false;
    }
  } else if (type == "removeAttribute") {
    operation->raw.kind = 8;
    if (!ReadRequiredInt32(isolate, context, object, "node", &operation->raw.node_id) ||
        !ReadRequiredString(isolate, context, object, "name", kMaximumNameUnits,
                            &operation->name_utf16)) {
      return false;
    }
  } else {
    return false;
  }

  operation->raw.namespace_utf16 = operation->namespace_utf16.empty()
                                       ? nullptr
                                       : operation->namespace_utf16.data();
  operation->raw.namespace_length = operation->namespace_utf16.size();
  operation->raw.name_utf16 = operation->name_utf16.empty()
                                  ? nullptr
                                  : operation->name_utf16.data();
  operation->raw.name_length = operation->name_utf16.size();
  operation->raw.value_utf16 = operation->value_utf16.empty()
                                   ? nullptr
                                   : operation->value_utf16.data();
  operation->raw.value_length = operation->value_utf16.size();
  return true;
}

void ThrowDocumentError(v8::Isolate *isolate, const std::string &message,
                        bool type_error, const char *name = nullptr) {
  v8::Local<v8::String> text;
  if (!v8::String::NewFromUtf8(isolate, message.data(),
                               v8::NewStringType::kNormal,
                               static_cast<int>(message.size()))
           .ToLocal(&text)) {
    text = v8::String::NewFromUtf8Literal(isolate,
                                         "문서 변경 호출이 실패했습니다");
  }
  v8::Local<v8::Value> exception = type_error
                                      ? v8::Exception::TypeError(text)
                                      : v8::Exception::Error(text);
  if (!type_error && name != nullptr) {
    auto context = isolate->GetCurrentContext();
    auto key = v8::String::NewFromUtf8Literal(isolate, "name");
    auto value = v8::String::NewFromUtf8(isolate, name).ToLocalChecked();
    exception.As<v8::Object>()->Set(context, key, value).Check();
  }
  isolate->ThrowException(exception);
}

void CommitDocumentBatch(const v8::FunctionCallbackInfo<v8::Value> &args) {
  ScopedSpinonTrace trace("SpinonR05:document-commit-bridge");
  auto *runtime = static_cast<SpinonV8Runtime *>(args.GetIsolate()->GetData(0));
  v8::Isolate *isolate = args.GetIsolate();
  v8::Local<v8::Context> context = isolate->GetCurrentContext();
  if (runtime->document_commit_active) {
    ThrowDocumentError(isolate, "문서 변경 묶음은 중첩 호출할 수 없습니다", true);
    return;
  }
  ScopedBoolean active(&runtime->document_commit_active);
  v8::TryCatch try_catch(isolate);
  if (args.Length() != 1 || !args[0]->IsArray()) {
    ThrowDocumentError(isolate,
                       "commitDocumentBatch(operations)는 배열 하나를 받아야 합니다",
                       true);
    try_catch.ReThrow();
    return;
  }
  auto array = args[0].As<v8::Array>();
  const uint32_t operation_count = array->Length();
  if (operation_count > kMaximumDocumentOperations) {
    ThrowDocumentError(isolate,
                       "문서 변경 묶음은 최대 256개 작업까지 허용합니다",
                       true);
    try_catch.ReThrow();
    return;
  }

  std::vector<OwnedDocumentOperation> owned;
  owned.reserve(operation_count);
  size_t batch_string_units = 0;
  for (uint32_t index = 0; index < operation_count; ++index) {
    v8::Local<v8::Value> value;
    if (!array->Get(context, index).ToLocal(&value)) {
      try_catch.ReThrow();
      return;
    }
    OwnedDocumentOperation operation;
    if (!ParseDocumentOperation(isolate, context, value, &operation)) {
      if (try_catch.HasCaught()) {
        try_catch.ReThrow();
        return;
      }
      ThrowDocumentError(isolate,
                         "문서 변경 작업의 종류·필드·문자열이 잘못되었습니다",
                         true);
      try_catch.ReThrow();
      return;
    }
    const size_t operation_string_units =
        operation.namespace_utf16.size() + operation.name_utf16.size() +
        operation.value_utf16.size();
    if (operation_string_units >
        kMaximumBatchStringUnits - batch_string_units) {
      ThrowDocumentError(isolate,
                         "문서 변경 묶음 문자열은 UTF-16 코드 단위 1048576개까지 허용합니다",
                         true);
      try_catch.ReThrow();
      return;
    }
    batch_string_units += operation_string_units;
    owned.push_back(std::move(operation));
  }

  if (runtime->document_commit_callback == nullptr) {
    ThrowDocumentError(isolate, "문서 변경 callback이 등록되지 않았습니다", false);
    try_catch.ReThrow();
    return;
  }
  std::vector<SpinonDocumentOperation> operations;
  operations.reserve(owned.size());
  for (const auto &operation : owned) operations.push_back(operation.raw);
  SpinonDocumentReceipt receipt{};
  char error[1024] = {};
  int32_t status;
  {
    ScopedSpinonTrace callback_trace("SpinonR05:document-commit-callback");
    status = runtime->document_commit_callback(
        runtime->document_user_data,
        args.Data()->IsTrue() ? SPINON_WRITER_RENDERER : SPINON_WRITER_DOM,
        operations.data(), operations.size(), &receipt,
        error, sizeof(error));
  }
  if (status != SPINON_DOCUMENT_CALLBACK_OK) {
    const char *name = status == SPINON_DOCUMENT_CALLBACK_QUOTA_EXCEEDED
                           ? "QuotaExceededError"
                           : nullptr;
    ThrowDocumentError(isolate,
                       error[0] == '\0' ? "문서 변경 묶음이 거부되었습니다"
                                        : std::string(error),
                       false, name);
    try_catch.ReThrow();
    return;
  }

  auto result = v8::Object::New(isolate);
  result->Set(context, v8::String::NewFromUtf8Literal(isolate, "changed"),
              v8::Boolean::New(isolate, receipt.changed != 0))
      .Check();
  result->Set(context,
              v8::String::NewFromUtf8Literal(isolate, "documentRevision"),
              v8::BigInt::NewFromUnsigned(isolate, receipt.document_revision))
      .Check();
  result->Set(context,
              v8::String::NewFromUtf8Literal(isolate, "renderTreeRevision"),
              v8::BigInt::NewFromUnsigned(isolate, receipt.render_tree_revision))
      .Check();
  result->Set(context, v8::String::NewFromUtf8Literal(isolate, "nodeCount"),
              v8::BigInt::NewFromUnsigned(isolate, receipt.node_count))
      .Check();
  args.GetReturnValue().Set(result);
}

// 어댑터가 초기화 때 한 번만 받아 보관한다. 일반 DOM 호출은 이 경로를 쓰지 않는다.
void ClaimRenderer(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *isolate = args.GetIsolate();
  auto *runtime = static_cast<SpinonV8Runtime *>(isolate->GetData(0));
  if (!runtime->tasks_enabled || runtime->renderer_claimed ||
      runtime->document_commit_active) {
    ThrowDocumentError(isolate, "이 세션에서는 렌더러를 추가할 수 없습니다", false);
    return;
  }
  v8::Local<v8::Function> commit;
  if (v8::Function::New(isolate->GetCurrentContext(), CommitDocumentBatch,
                        v8::True(isolate), 1, v8::ConstructorBehavior::kThrow)
          .ToLocal(&commit)) {
    runtime->renderer_claimed = true;
    args.GetReturnValue().Set(commit);
  }
}

void ReadDocument(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *runtime = static_cast<SpinonV8Runtime *>(args.GetIsolate()->GetData(0));
  v8::Isolate *isolate = args.GetIsolate();
  v8::Local<v8::Context> context = isolate->GetCurrentContext();
  if (args.Length() < 2 || args.Length() > 4 || !args[0]->IsInt32() ||
      !args[1]->IsInt32() || (args.Length() > 2 && !args[2]->IsInt32()) ||
      (args.Length() > 3 && !args[3]->IsString())) {
    ThrowDocumentError(isolate,
                       "readDocument(kind, nodeId, index?, name?) 인자가 잘못되었습니다",
                       true);
    return;
  }
  if (runtime->document_query_callback == nullptr) {
    ThrowDocumentError(isolate, "문서 조회 callback이 등록되지 않았습니다", false);
    return;
  }

  std::vector<uint16_t> name;
  if (args.Length() > 3) {
    v8::Local<v8::String> input = args[3].As<v8::String>();
    // 인라인 선언과 규칙 편집은 이름보다 긴 CSS 본문을 받는다.
    constexpr int32_t kInlineStyleQuery = 11;
    constexpr int32_t kSheetRuleQuery = 20;
    constexpr int32_t kRuleStyleQuery = 21;
    constexpr int32_t kInsertTreeQuery = 22;
    constexpr int32_t kParseSheetQuery = 23;
    constexpr int32_t kMediaListQuery = 24;
    const int32_t kind = args[0].As<v8::Int32>()->Value();
    if (kind == kInlineStyleQuery || kind == kSheetRuleQuery ||
        kind == kRuleStyleQuery || kind == kInsertTreeQuery ||
        kind == kParseSheetQuery || kind == kMediaListQuery) {
      if (input->Length() > kMaximumValueUnits) {
        ThrowDocumentError(isolate, "QuotaExceededError: CSS 요청이 너무 깁니다", true);
        return;
      }
    } else if (input->Length() > kMaximumNameUnits) {
      ThrowDocumentError(isolate, "조회 이름이 허용 길이를 초과했습니다", true);
      return;
    }
    v8::String::Value value(isolate, input);
    if (*value != nullptr) name.assign(*value, *value + value.length());
  }

  SpinonDocumentQuery query{};
  query.kind = args[0].As<v8::Int32>()->Value();
  query.node_id = args[1].As<v8::Int32>()->Value();
  query.index = args.Length() > 2 ? args[2].As<v8::Int32>()->Value() : 0;
  query.name_utf16 = name.empty() ? nullptr : name.data();
  query.name_length = name.size();
  // 제출한 장면은 크기 조회와 복사 사이에도 바뀐다. 고정된 수치와 키워드만 한 번 읽는다.
  constexpr int32_t kLayoutQuery = 10;
  uint16_t layout[2048];
  if (query.kind == kLayoutQuery) {
    query.output_utf16 = layout;
    query.output_capacity = sizeof(layout) / sizeof(layout[0]);
  }
  SpinonDocumentQueryResult result{};
  char error[1024] = {};
  int32_t status = runtime->document_query_callback(
      runtime->document_user_data, &query, &result, error, sizeof(error));
  if (status != SPINON_DOCUMENT_CALLBACK_OK &&
      status != SPINON_DOCUMENT_CALLBACK_BUFFER_TOO_SMALL) {
    ThrowDocumentError(isolate,
                       error[0] == '\0' ? "문서 조회가 거부되었습니다"
                                        : std::string(error),
                       false);
    return;
  }
  // 글꼴 목록만 작성자가 정한 길이다. 첫 응답이 넘치면 같은 문서와 장면의 유효성을 다시 확인한다.
  const bool retry_family = query.kind == kLayoutQuery && query.index == 1 &&
                            status == SPINON_DOCUMENT_CALLBACK_BUFFER_TOO_SMALL &&
                            result.output_length > query.output_capacity;
  if (query.kind == kLayoutQuery && !retry_family &&
      (status != SPINON_DOCUMENT_CALLBACK_OK || result.output_length > query.output_capacity)) {
    ThrowDocumentError(isolate, "레이아웃 조회 결과가 허용 길이를 초과했습니다", false);
    return;
  }
  if (result.output_length > 16'777'216) {
    ThrowDocumentError(isolate, "문서 조회 결과가 허용 길이를 초과했습니다", false);
    return;
  }
  std::vector<uint16_t> output;
  try {
    output.resize(result.output_length);
  } catch (const std::bad_alloc &) {
    ThrowDocumentError(isolate, "문서 조회 문자열 버퍼를 확보하지 못했습니다", false);
    return;
  }
  if (query.kind == kLayoutQuery && !retry_family) {
    std::copy_n(layout, result.output_length, output.begin());
  } else if (!output.empty()) {
    query.output_utf16 = output.data();
    query.output_capacity = output.size();
    status = runtime->document_query_callback(
        runtime->document_user_data, &query, &result, error, sizeof(error));
    if (status != SPINON_DOCUMENT_CALLBACK_OK || result.output_length > output.size()) {
      ThrowDocumentError(isolate,
                         error[0] == '\0' ? "문서 조회 결과를 읽지 못했습니다"
                                          : std::string(error),
                         false);
      return;
    }
    // 다시 읽는 동안 장면이 바뀌면 새 응답의 길이와 상태만 사용한다.
    output.resize(result.output_length);
  }

  auto text = output.empty()
                  ? v8::String::Empty(isolate)
                  : v8::String::NewFromTwoByte(
                        isolate, output.data(), v8::NewStringType::kNormal,
                        static_cast<int>(output.size()));
  if (text.IsEmpty()) {
    ThrowDocumentError(isolate, "문서 조회 문자열을 만들지 못했습니다", false);
    return;
  }
  auto value = v8::Object::New(isolate);
  value->Set(context, v8::String::NewFromUtf8Literal(isolate, "exists"),
             v8::Boolean::New(isolate, result.exists != 0))
      .Check();
  value->Set(context, v8::String::NewFromUtf8Literal(isolate, "value"),
             v8::Int32::New(isolate, result.value))
      .Check();
  value->Set(context, v8::String::NewFromUtf8Literal(isolate, "text"),
             text.ToLocalChecked())
      .Check();
  args.GetReturnValue().Set(value);
}

void GetNodeWrapper(const v8::FunctionCallbackInfo<v8::Value> &args) {
  v8::Isolate *isolate = args.GetIsolate();
  auto *runtime = static_cast<SpinonV8Runtime *>(isolate->GetData(0));
  if (args.Length() != 1 || !args[0]->IsInt32() ||
      args[0].As<v8::Int32>()->Value() <= 0) {
    ThrowDocumentError(isolate, "getNodeWrapper(id) 인자가 잘못되었습니다", true);
    return;
  }
  const int32_t id = args[0].As<v8::Int32>()->Value();
  auto found = runtime->node_wrappers.find(id);
  if (found == runtime->node_wrappers.end() || found->second.IsEmpty()) {
    args.GetReturnValue().Set(v8::Undefined(isolate));
    return;
  }
  args.GetReturnValue().Set(found->second.Get(isolate));
}

void RegisterNodeWrapper(const v8::FunctionCallbackInfo<v8::Value> &args) {
  v8::Isolate *isolate = args.GetIsolate();
  auto *runtime = static_cast<SpinonV8Runtime *>(isolate->GetData(0));
  if (args.Length() != 2 || !args[0]->IsInt32() ||
      args[0].As<v8::Int32>()->Value() <= 0 || !args[1]->IsObject() ||
      args[1]->IsNull()) {
    ThrowDocumentError(isolate,
                       "registerNodeWrapper(id, wrapper) 인자가 잘못되었습니다",
                       true);
    return;
  }
  const int32_t id = args[0].As<v8::Int32>()->Value();
  auto wrapper = args[1].As<v8::Object>();
  auto found = runtime->node_wrappers.find(id);
  if (found != runtime->node_wrappers.end()) {
    if (!found->second.IsEmpty()) {
      args.GetReturnValue().Set(found->second == wrapper);
      return;
    }
    found->second.Reset(isolate, wrapper);
    found->second.SetWeak();
    args.GetReturnValue().Set(true);
    return;
  }
  try {
    v8::Global<v8::Object> weak_wrapper(isolate, wrapper);
    weak_wrapper.SetWeak();
    runtime->node_wrappers.emplace(id, std::move(weak_wrapper));
  } catch (const std::bad_alloc &) {
    ThrowDocumentError(isolate, "Node wrapper registry 메모리를 확보하지 못했습니다",
                       false);
    return;
  }
  args.GetReturnValue().Set(true);
}

void UnregisterNodeWrapper(const v8::FunctionCallbackInfo<v8::Value> &args) {
  v8::Isolate *isolate = args.GetIsolate();
  auto *runtime = static_cast<SpinonV8Runtime *>(isolate->GetData(0));
  if (args.Length() != 2 || !args[0]->IsInt32() ||
      args[0].As<v8::Int32>()->Value() <= 0 || !args[1]->IsObject() ||
      args[1]->IsNull()) {
    ThrowDocumentError(isolate,
                       "unregisterNodeWrapper(id, wrapper) 인자가 잘못되었습니다",
                       true);
    return;
  }
  const int32_t id = args[0].As<v8::Int32>()->Value();
  auto found = runtime->node_wrappers.find(id);
  if (found != runtime->node_wrappers.end() && !found->second.IsEmpty() &&
      found->second == args[1].As<v8::Object>()) {
    found->second.Reset();
    runtime->node_wrappers.erase(found);
    args.GetReturnValue().Set(true);
    return;
  }
  args.GetReturnValue().Set(false);
}

#if defined(SPINON_ENABLE_S03_DOM_GC_FIXTURE) && SPINON_ENABLE_S03_DOM_GC_FIXTURE
void RejectCollectionAllocationForTesting(
    const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *runtime = static_cast<SpinonV8Runtime *>(args.GetIsolate()->GetData(0));
  const int target = args.Length() == 1 && args[0]->IsInt32()
                         ? args[0].As<v8::Int32>()->Value() : 0;
  if ((target != 1 && target != 2) || runtime->reject_roots || runtime->reject_reclaimed) {
    ThrowDocumentError(args.GetIsolate(), "회수 검사 한 번에 버퍼 하나만 지정할 수 있습니다", true);
    return;
  }
  runtime->reject_roots = target == 1;
  runtime->reject_reclaimed = target == 2;
}

void RequestLifecycleCollectionForTesting(
    const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *runtime = static_cast<SpinonV8Runtime *>(args.GetIsolate()->GetData(0));
  if (args.Length() != 0) {
    ThrowDocumentError(args.GetIsolate(),
                       "requestLifecycleCollectionForTesting()은 인자를 받지 않습니다",
                       true);
    return;
  }
  runtime->request_collection_for_testing = true;
}
#endif

void OnEvent(const v8::FunctionCallbackInfo<v8::Value> &args) {
  auto *runtime = static_cast<SpinonV8Runtime *>(args.GetIsolate()->GetData(0));
  if (args.Length() != 1 || !args[0]->IsFunction()) {
    args.GetIsolate()->ThrowException(v8::String::NewFromUtf8Literal(
        args.GetIsolate(), "spinon.onEvent(handler) requires a function"));
    return;
  }
  runtime->event_handler.Reset(args.GetIsolate(), args[0].As<v8::Function>());
}

std::string ExceptionText(v8::Isolate *isolate, v8::TryCatch &try_catch) {
#ifdef SPINON_CLI_PREVIEW
  spinon_preview::Exception(isolate, try_catch);
#endif
  v8::String::Utf8Value text(isolate, try_catch.Exception());
  return *text ? *text : "unknown JavaScript error";
}

bool Enter(SpinonV8Runtime *runtime, v8::Local<v8::Context> *context) {
  if (!runtime || !runtime->isolate || runtime->context.IsEmpty()) return false;
  *context = runtime->context.Get(runtime->isolate);
  return !context->IsEmpty();
}

int32_t CollectDocumentAtSafePoint(SpinonV8Runtime *runtime) {
#if defined(SPINON_ENABLE_S03_DOM_GC_FIXTURE) && SPINON_ENABLE_S03_DOM_GC_FIXTURE
  spinon_fixture::ResetAfterScan reset{runtime->reject_roots, runtime->reject_reclaimed};
  if (runtime->request_collection_for_testing) {
    runtime->request_collection_for_testing = false;
    runtime->isolate->LowMemoryNotification();
  }
  spinon_fixture::CollectionClock scan_clock;
#endif
  using Clock = std::chrono::steady_clock;
  const auto scan_started = Clock::now();
  auto &stats = runtime->document_collection_stats;
  if (stats.scan_count != UINT64_MAX) ++stats.scan_count;
  const auto scan_started_ns = std::chrono::duration_cast<std::chrono::nanoseconds>(
                                   scan_started.time_since_epoch())
                                   .count();
  stats.last_scan_start_ns = scan_started_ns < 0
                                 ? 0
                                 : static_cast<uint64_t>(scan_started_ns);
  auto finish_scan = [&]() {
    const auto duration = std::chrono::duration_cast<std::chrono::microseconds>(
                              Clock::now() - scan_started)
                              .count();
    stats.last_scan_duration_us = duration < 0 ? 0 : static_cast<uint64_t>(duration);
    stats.wrapper_root_buffer_bytes =
        VectorPayloadBytes(runtime->wrapper_root_ids);
    stats.reclaimed_node_buffer_bytes =
        VectorPayloadBytes(runtime->reclaimed_node_ids);
  };
  auto defer = [&](const char *message) {
    // callback과 같은 크기다. 마지막 문자는 초기값인 NUL을 유지한다.
    std::strncpy(runtime->collection_error, message, sizeof(runtime->collection_error) - 1);
    if (stats.deferred_count != UINT64_MAX) ++stats.deferred_count;
    finish_scan();
    return -1;
  };
  auto poison = [&](const char *message) {
    runtime->document_collection_poisoned = true;
    stats.runtime_poisoned = 1;
    return defer(message);
  };
  if (runtime->document_collect_callback == nullptr) {
    return defer("문서 회수 callback이 등록되지 않았습니다");
  }

  runtime->wrapper_root_ids.clear();
  stats.scanned_handle_count = runtime->node_wrappers.size();
  stats.live_handle_count = 0;
  stats.empty_handle_count = 0;
  for (const auto &entry : runtime->node_wrappers) {
    if (entry.second.IsEmpty()) {
      ++stats.empty_handle_count;
    } else {
      ++stats.live_handle_count;
    }
  }
  try {
    for (const auto &entry : runtime->node_wrappers) {
      if (entry.second.IsEmpty()) continue;
      if (runtime->wrapper_root_ids.size() ==
          runtime->wrapper_root_ids.max_size()) {
        return defer("Node wrapper root buffer 크기가 지원 범위를 넘었습니다");
      }
      runtime->wrapper_root_ids.push_back(entry.first);
    }
  } catch (const std::bad_alloc &) {
    return defer("Node wrapper root buffer 메모리를 확보하지 못했습니다");
  }

  size_t reclaimed_count = 0;
  char callback_error[sizeof(runtime->collection_error)] = {};
  auto collect = [&]() {
    return runtime->document_collect_callback(
        runtime->document_user_data,
        runtime->wrapper_root_ids.empty() ? nullptr
                                          : runtime->wrapper_root_ids.data(),
        runtime->wrapper_root_ids.size(), runtime->reclaimed_node_ids.data(),
        runtime->reclaimed_node_ids.size(), &reclaimed_count, callback_error,
        sizeof(callback_error));
  };
  int32_t status = collect();
  if (status == SPINON_DOCUMENT_CALLBACK_BUFFER_TOO_SMALL) {
    const size_t required_capacity = reclaimed_count;
    if (required_capacity <= runtime->reclaimed_node_ids.size()) {
      return poison("HostDocument 회수 callback의 필요 buffer 크기가 잘못되었습니다");
    }
    if (required_capacity > runtime->reclaimed_node_ids.max_size()) {
      return defer("HostDocument 회수 결과 buffer 크기가 지원 범위를 넘었습니다");
    }
    size_t grown_size = required_capacity;
    const size_t current_size = runtime->reclaimed_node_ids.size();
    if (current_size > 0 &&
        current_size <= runtime->reclaimed_node_ids.max_size() / 2) {
      const size_t doubled_size = current_size * 2;
      if (grown_size < doubled_size) grown_size = doubled_size;
    }
    try {
      runtime->reclaimed_node_ids.resize(grown_size);
    } catch (const std::bad_alloc &) {
      return defer("HostDocument 회수 결과 buffer 메모리를 확보하지 못했습니다");
    }
    reclaimed_count = 0;
    callback_error[0] = '\0';
    status = collect();
  }
  if (status != SPINON_DOCUMENT_CALLBACK_OK) {
    return defer(callback_error[0] == '\0'
                     ? "HostDocument weak wrapper 회수가 실패했습니다"
                     : callback_error);
  }
  if (reclaimed_count > runtime->reclaimed_node_ids.size()) {
    return poison("HostDocument 회수 callback이 출력 buffer 범위를 넘었습니다");
  }

  int32_t previous_id = 0;
  for (size_t index = 0; index < reclaimed_count; ++index) {
    const int32_t id = runtime->reclaimed_node_ids[index];
    if (id <= previous_id) {
      return poison("HostDocument 회수 결과 ID가 오름차순 고유값이 아닙니다");
    }
    previous_id = id;
    auto found = runtime->node_wrappers.find(id);
    if (found != runtime->node_wrappers.end() && !found->second.IsEmpty()) {
      return poison("HostDocument가 live JavaScript wrapper를 회수했습니다");
    }
  }
  for (size_t index = 0; index < reclaimed_count; ++index) {
    auto found = runtime->node_wrappers.find(runtime->reclaimed_node_ids[index]);
    if (found == runtime->node_wrappers.end()) continue;
    found->second.Reset();
    runtime->node_wrappers.erase(found);
  }
  finish_scan();
  return 0;
}
}  // namespace

#include "spinon_diagnostics.inc"
#include "spinon_encoding.inc"
#include "spinon_random.inc"
#include "spinon_tasks.inc"
#include "spinon_url.inc"
#include "spinon_network.inc"
#include "spinon_settings.inc"
#include "spinon_fetch.inc"
#include "spinon_modules.inc"
#include "spinon_frames.inc"

#ifdef SPINON_NATIVE_MODULE
#include "spinon_module_binding.inc"
#endif

extern "C" SpinonV8Runtime *spinon_v8_runtime_new(
    SpinonNodeCallback node_callback, SpinonTextCallback text_callback,
    SpinonDocumentCommitCallback document_commit_callback,
    SpinonDocumentQueryCallback document_query_callback,
    SpinonDocumentCollectCallback document_collect_callback, void *user_data,
    void *document_user_data) {
  std::call_once(platform_once, InitializeV8);
  auto *runtime = new (std::nothrow) SpinonV8Runtime;
  if (runtime == nullptr) return nullptr;
  runtime->node_callback = node_callback;
  runtime->text_callback = text_callback;
  runtime->document_commit_callback = document_commit_callback;
  runtime->document_query_callback = document_query_callback;
  runtime->document_collect_callback = document_collect_callback;
  runtime->user_data = user_data;
  runtime->document_user_data = document_user_data;

  v8::Isolate::CreateParams params;
  runtime->allocator = v8::ArrayBuffer::Allocator::NewDefaultAllocator();
  params.array_buffer_allocator = runtime->allocator;
  runtime->isolate = v8::Isolate::New(params);
  if (!runtime->isolate) {
    delete runtime->allocator;
    delete runtime;
    return nullptr;
  }
  runtime->isolate->SetData(0, runtime);
  bool facade_initialized = false;
  {
    v8::Isolate::Scope isolate_scope(runtime->isolate);
    v8::HandleScope handle_scope(runtime->isolate);
    auto global = v8::ObjectTemplate::New(runtime->isolate);
    auto spinon = v8::ObjectTemplate::New(runtime->isolate);
    spinon->Set(runtime->isolate, "createNode",
                 v8::FunctionTemplate::New(runtime->isolate, CreateNode));
    spinon->Set(runtime->isolate, "setText",
                 v8::FunctionTemplate::New(runtime->isolate, SetText));
    spinon->Set(runtime->isolate, "onEvent",
                 v8::FunctionTemplate::New(runtime->isolate, OnEvent));
    auto internal = v8::ObjectTemplate::New(runtime->isolate);
    internal->Set(runtime->isolate, "claimRenderer",
                  v8::FunctionTemplate::New(runtime->isolate, ClaimRenderer));
    internal->Set(runtime->isolate, "commitDocumentBatch",
                  v8::FunctionTemplate::New(runtime->isolate,
                                            CommitDocumentBatch));
    internal->Set(runtime->isolate, "readDocument",
                  v8::FunctionTemplate::New(runtime->isolate, ReadDocument));
    internal->Set(runtime->isolate, "getNodeWrapper",
                  v8::FunctionTemplate::New(runtime->isolate, GetNodeWrapper));
    internal->Set(runtime->isolate, "registerNodeWrapper",
                  v8::FunctionTemplate::New(runtime->isolate,
                                            RegisterNodeWrapper));
    internal->Set(runtime->isolate, "unregisterNodeWrapper",
                  v8::FunctionTemplate::New(runtime->isolate,
                                            UnregisterNodeWrapper));
#if defined(SPINON_ENABLE_S03_DOM_GC_FIXTURE) && SPINON_ENABLE_S03_DOM_GC_FIXTURE
    internal->Set(runtime->isolate, "rejectCollectionAllocationForTesting",
                  v8::FunctionTemplate::New(runtime->isolate,
                                            RejectCollectionAllocationForTesting));
    internal->Set(runtime->isolate, "requestLifecycleCollectionForTesting",
                  v8::FunctionTemplate::New(
                      runtime->isolate,
                      RequestLifecycleCollectionForTesting));
#endif
    spinon->Set(runtime->isolate, "__internal", internal);
    global->Set(runtime->isolate, "spinon", spinon);
#ifdef SPINON_NATIVE_MODULE
    global->Set(runtime->isolate, "spinonNative",
                v8::FunctionTemplate::New(runtime->isolate, NativeExtension));
#endif
    runtime->context.Reset(
        runtime->isolate, v8::Context::New(runtime->isolate, nullptr, global));
    v8::Local<v8::Context> context = runtime->context.Get(runtime->isolate);
    v8::Context::Scope context_scope(context);
#ifdef SPINON_CLI_INSPECTOR
    runtime->inspector = std::make_unique<spinon_preview::Inspector>(runtime->isolate, context);
#endif
    auto source = v8::String::NewFromUtf8(runtime->isolate, kDomFacadeSource);
    v8::Local<v8::Script> script;
    v8::Local<v8::Value> install, observers, addresses;
    if (source.IsEmpty() ||
        !v8::Script::Compile(context, source.ToLocalChecked()).ToLocal(&script) ||
        !script->Run(context).ToLocal(&install) || !install->IsFunction() ||
        !install.As<v8::Function>()->Get(context, v8::String::NewFromUtf8Literal(
            runtime->isolate, "observers")).ToLocal(&observers) || !observers->IsFunction() ||
        !install.As<v8::Function>()->Get(context, v8::String::NewFromUtf8Literal(
            runtime->isolate, "addresses")).ToLocal(&addresses) || !addresses->IsFunction()) {
      facade_initialized = false;
    } else {
      runtime->install_dom_events.Reset(runtime->isolate, install.As<v8::Function>());
      runtime->install_dom_addresses.Reset(runtime->isolate, addresses.As<v8::Function>());
      runtime->layout_observers.Reset(runtime->isolate, observers.As<v8::Function>());
      facade_initialized = true;
    }
  }
  if (!facade_initialized) {
    {
      v8::Isolate::Scope isolate_scope(runtime->isolate);
      runtime->context.Reset();
    }
    runtime->isolate->Dispose();
    delete runtime->allocator;
    delete runtime;
    return nullptr;
  }
  return runtime;
}

extern "C" int32_t spinon_v8_runtime_eval(SpinonV8Runtime *runtime,
                                             const char *source) {
  if (!runtime || !source) return -1;
  runtime->error.clear();
  if (runtime->document_collection_poisoned) {
    runtime->error = "HostDocument 회수 경계가 손상되어 세션 재생성이 필요합니다";
    return -1;
  }
  runtime->was_terminated = false;
  v8::Isolate::Scope isolate_scope(runtime->isolate);
  const int32_t result = [&]() {
    v8::HandleScope handle_scope(runtime->isolate);
    v8::Local<v8::Context> context;
    if (!Enter(runtime, &context)) {
      runtime->error = "V8 Context가 준비되지 않았습니다";
      return -1;
    }
    v8::Context::Scope context_scope(context);
    v8::TryCatch try_catch(runtime->isolate);
    auto text = v8::String::NewFromUtf8(runtime->isolate, source);
    if (text.IsEmpty()) {
      runtime->error = "JavaScript source is not valid UTF-8";
      return -1;
    }
    v8::Local<v8::Script> script;
    bool compiled = v8::Script::Compile(context, text.ToLocalChecked()).ToLocal(&script);
#ifdef SPINON_CLI_PREVIEW
    if (compiled && !runtime->preview_script &&
        std::string_view(source).starts_with(spinon_preview::kStart)) {
      runtime->preview_script = script->GetUnboundScript()->GetId();
      runtime->isolate->SetCaptureStackTraceForUncaughtExceptions(true, 8);
    }
#endif
    if (!compiled || script->Run(context).IsEmpty()) {
      runtime->was_terminated = try_catch.HasTerminated();
      runtime->error = ExceptionText(runtime->isolate, try_catch);
      return -1;
    }
    runtime->isolate->PerformMicrotaskCheckpoint();
    return runtime->error.empty() && !runtime->was_terminated ? 0 : -1;
  }();
  FinishTaskDiagnostics(runtime);
  CollectDocumentAtSafePoint(runtime);
  return result;
}

extern "C" int32_t spinon_v8_runtime_dispatch(SpinonV8Runtime *runtime,
                                                 int32_t node_id) {
  return spinon_v8_runtime_dispatch_text(runtime, node_id, nullptr, 0);
}

static int32_t DispatchEvent(SpinonV8Runtime *runtime, int32_t node_id,
                             const uint16_t *text, int32_t length, double top, double height,
                             bool presented = false, int32_t selection = -1,
                             int32_t from = 0, int32_t to = 0) {
  if (length < 0 || length > 1048576 || (length && !text)) return -1;
  if (!runtime) return -1;
  runtime->error.clear();
  if (runtime->document_collection_poisoned) {
    runtime->error = "HostDocument 회수 경계가 손상되어 세션 재생성이 필요합니다";
    return -1;
  }
  runtime->was_terminated = false;
  v8::Isolate::Scope isolate_scope(runtime->isolate);
  const int32_t result = [&]() {
    v8::HandleScope handle_scope(runtime->isolate);
    v8::Local<v8::Context> context;
    if (!Enter(runtime, &context)) {
      runtime->error = "V8 Context가 준비되지 않았습니다";
      return -1;
    }
    v8::Context::Scope context_scope(context);
    if (runtime->event_handler.IsEmpty()) {
      runtime->error = "JavaScript registered no event handler";
      return -1;
    }
    v8::TryCatch try_catch(runtime->isolate);
    auto handler = runtime->event_handler.Get(runtime->isolate);
    v8::Local<v8::Value> arguments[5] = {
        v8::Int32::New(runtime->isolate, node_id)};
    int argument_count = 1;
    if (presented) {
      if (runtime->activate_control.IsEmpty() || !runtime->renderer_claimed) {
        runtime->error = "문서 렌더러의 입력 경로가 준비되지 않았습니다";
        return -1;
      }
      arguments[1] = handler;
      handler = runtime->activate_control.Get(runtime->isolate);
      argument_count = 2;
      if (from != to) {
        arguments[argument_count++] = v8::Int32::New(runtime->isolate, from);
        arguments[argument_count++] = v8::Int32::New(runtime->isolate, to);
      }
      if (selection >= 0) {
        arguments[argument_count++] = v8::Boolean::New(runtime->isolate, selection != 0);
      }
    } else if (height > 0) {
      argument_count = 3;
      arguments[1] = v8::Number::New(runtime->isolate, top);
      arguments[2] = v8::Number::New(runtime->isolate, height);
    } else if (text) {
      v8::Local<v8::String> value;
      if (!v8::String::NewFromTwoByte(runtime->isolate, text,
            v8::NewStringType::kNormal, length).ToLocal(&value)) {
        runtime->error = "입력 문자열 생성 실패";
        return -1;
      }
      if (runtime->renderer_claimed && !runtime->activate_control.IsEmpty()) {
        // 이 경로는 세션이 현재 장면의 편집 대상을 확인한 뒤 호출한다.
        arguments[1] = handler;
        arguments[2] = value;
        handler = runtime->activate_control.Get(runtime->isolate);
        argument_count = 3;
      } else {
        arguments[1] = value;
        argument_count = 2;
      }
    }
    {
      ScopedSpinonTrace handler_trace("SpinonR05:v8-handler-call");
      if (handler->Call(context, context->Global(), argument_count, arguments).IsEmpty()) {
        runtime->was_terminated = try_catch.HasTerminated();
        runtime->error = ExceptionText(runtime->isolate, try_catch);
        return -1;
      }
    }
    {
      ScopedSpinonTrace microtask_trace("SpinonR05:v8-microtasks");
      runtime->isolate->PerformMicrotaskCheckpoint();
    }
    return runtime->error.empty() && !runtime->was_terminated ? 0 : -1;
  }();
  FinishTaskDiagnostics(runtime);
  {
    ScopedSpinonTrace collection_trace("SpinonR05:document-safe-point");
    CollectDocumentAtSafePoint(runtime);
  }
  return result;
}

extern "C" int32_t spinon_v8_runtime_editor_focus(SpinonV8Runtime *runtime, int32_t node_id,
                                                   int32_t from, int32_t to, int32_t selection) {
  if (node_id <= 0 || from < 0 || to < 0 || from == to ||
      node_id != (to ? to : from) || selection < -1 || selection > 1) return -1;
  return DispatchEvent(runtime, node_id, nullptr, 0, 0, 0, true, selection, from, to);
}

extern "C" int32_t spinon_v8_runtime_selection(SpinonV8Runtime *runtime, int32_t node_id,
                                                int32_t expanded) {
  if (node_id <= 0 || (expanded != 0 && expanded != 1)) return -1;
  return DispatchEvent(runtime, node_id, nullptr, 0, 0, 0, true, expanded);
}

extern "C" int32_t spinon_v8_runtime_activate(SpinonV8Runtime *runtime, int32_t node_id) {
  if (node_id <= 0) return -1;
  return DispatchEvent(runtime, node_id, nullptr, 0, 0, 0, true);
}

extern "C" int32_t spinon_v8_runtime_dispatch_text(SpinonV8Runtime *runtime,
                                                   int32_t node_id,
                                                   const uint16_t *text,
                                                   int32_t length) {
  return DispatchEvent(runtime, node_id, text, length, 0, 0);
}

extern "C" int32_t spinon_v8_runtime_dispatch_viewport(
    SpinonV8Runtime *runtime, double top, double height) {
  if (!std::isfinite(top) || !std::isfinite(height) || top < 0 || height <= 0) return -1;
  return DispatchEvent(runtime, 0, nullptr, 0, top, height);
}

extern "C" int32_t spinon_v8_runtime_notify_memory_pressure(
    SpinonV8Runtime *runtime, int32_t level) {
  if (!runtime || !runtime->isolate) return -1;

  v8::MemoryPressureLevel v8_level;
  switch (level) {
    case SPINON_V8_MEMORY_PRESSURE_NONE:
      v8_level = v8::MemoryPressureLevel::kNone;
      break;
    case SPINON_V8_MEMORY_PRESSURE_MODERATE:
      v8_level = v8::MemoryPressureLevel::kModerate;
      break;
    case SPINON_V8_MEMORY_PRESSURE_CRITICAL:
      v8_level = v8::MemoryPressureLevel::kCritical;
      break;
    default:
      return -1;
  }

  runtime->isolate->MemoryPressureNotification(v8_level);
  return 0;
}

extern "C" const char *spinon_v8_runtime_last_error(
    SpinonV8Runtime *runtime) {
  return runtime ? runtime->error.c_str() : "null runtime";
}

extern "C" const char *spinon_v8_runtime_last_collection_error(
    SpinonV8Runtime *runtime) {
  return runtime ? runtime->collection_error : "null runtime";
}

extern "C" void spinon_v8_runtime_document_collection_stats(
    SpinonV8Runtime *runtime, SpinonDocumentCollectionStats *stats) {
  if (stats == nullptr) return;
  *stats = runtime ? runtime->document_collection_stats
                   : SpinonDocumentCollectionStats{};
}

extern "C" int32_t spinon_v8_runtime_was_terminated(
    SpinonV8Runtime *runtime) {
  return runtime && runtime->was_terminated ? 1 : 0;
}

extern "C" void spinon_v8_runtime_terminate(SpinonV8Runtime *runtime) {
  if (runtime && runtime->isolate) runtime->isolate->TerminateExecution();
}

extern "C" void spinon_v8_runtime_cancel_termination(
    SpinonV8Runtime *runtime) {
  if (runtime && runtime->isolate) runtime->isolate->CancelTerminateExecution();
}

extern "C" uint64_t spinon_v8_current_thread_id() {
#if defined(__ANDROID__) || defined(__linux__)
  return static_cast<uint64_t>(syscall(SYS_gettid));
#elif defined(__APPLE__)
  uint64_t thread_id = 0;
  if (pthread_threadid_np(nullptr, &thread_id) == 0) return thread_id;
  return static_cast<uint64_t>(reinterpret_cast<uintptr_t>(pthread_self()));
#else
  return 0;
#endif
}

extern "C" void spinon_v8_runtime_free(SpinonV8Runtime *runtime) {
  if (!runtime) return;
  {
    v8::Isolate::Scope isolate_scope(runtime->isolate);
#ifdef SPINON_CLI_INSPECTOR
    v8::HandleScope handle_scope(runtime->isolate);
    runtime->inspector.reset();
    runtime->original_console.clear();
#endif
    runtime->diagnostics.pending.clear();
    runtime->diagnostics.events.clear();
    runtime->diagnostics.outstanding.clear();
    runtime->diagnostics.notify.Reset();
    runtime->layout_observers.Reset();
    runtime->frame_callbacks.clear();
    runtime->settings_reply.Reset();
    runtime->network_reply.Reset();
    runtime->body_pool.Clear();
    runtime->timers.clear();
    runtime->decoders.clear();
    runtime->node_wrappers.clear();
    runtime->event_handler.Reset();
    runtime->install_dom_events.Reset();
    runtime->install_dom_addresses.Reset();
    runtime->activate_control.Reset();
    runtime->send_transition.Reset();
    runtime->waiting_modules.clear();
    runtime->modules.clear();
    runtime->context.Reset();
  }
  runtime->isolate->Dispose();
  delete runtime->allocator;
  delete runtime;
}
