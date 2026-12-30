#include <android/log.h>
#include <android/native_window_jni.h>
#include <jni.h>
#include "app.h"
#include "android_emoji.h"

struct AndroidHost : AppHost {
  using AppHost::AppHost;
  ANativeWindow *window = nullptr;
  jweak activity = nullptr;
  bool observing = false;
  void detach() {
    if (!window) return;
#ifdef SPINON_CLI_PREVIEW
    spinon_preview::DocumentTree(nullptr, 0);
#endif
    spinon_runtime_gpu_host_destroy_renderer(host, report, sizeof(report));
    ANativeWindow_release(window);
    window = nullptr;
  }
  ~AndroidHost() { detach(); }
  bool result(bool ok) {
    status(ok);
#ifndef SPINON_CLI_PREVIEW
    __android_log_print(ok ? ANDROID_LOG_INFO : ANDROID_LOG_ERROR, "SpinonDocument", "%s", report);
#endif
    return ok;
  }
};

static AndroidHost *app(jlong ptr) { return reinterpret_cast<AndroidHost *>(ptr); }

extern "C" JNIEXPORT jlong JNICALL
Java_dev_spinon_counter_SpinonActivity_create(JNIEnv *env, jobject owner, jstring directory) {
  spinon_emoji::install(env);
  if (env->ExceptionCheck()) return 0;
  const char *path = env->GetStringUTFChars(directory, nullptr);
  if (!path) return 0;
  auto *host = new AndroidHost(path);
  env->ReleaseStringUTFChars(directory, path);
  JavaVM *vm = nullptr;
  auto method = env->GetMethodID(env->GetObjectClass(owner), "schedule", "(J)V");
  if (method && env->GetJavaVM(&vm) == JNI_OK) {
    jweak activity = host->activity = env->NewWeakGlobalRef(owner);
    if (activity) host->observing = host->watch([vm, activity, method](uint64_t epoch) {
      JNIEnv *thread = nullptr;
      jint status = vm->GetEnv(reinterpret_cast<void **>(&thread), JNI_VERSION_1_6);
      if (status == JNI_EDETACHED) {
        if (vm->AttachCurrentThread(&thread, nullptr) != JNI_OK) return;
      } else if (status != JNI_OK) return;
      if (auto target = thread->NewLocalRef(activity)) {
        thread->CallVoidMethod(target, method, static_cast<jlong>(epoch));
        thread->DeleteLocalRef(target);
      }
      if (thread->ExceptionCheck()) thread->ExceptionClear();
      if (status == JNI_EDETACHED) vm->DetachCurrentThread();
    });
  }
  return reinterpret_cast<jlong>(host);
}

extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_counter_SpinonActivity_platformEvents(JNIEnv *, jclass) {
#ifdef SPINON_PLATFORM_EVENTS
  return true;
#else
  return false;
#endif
}

extern "C" JNIEXPORT jint JNICALL
Java_dev_spinon_counter_SpinonActivity_platformState(JNIEnv *, jclass, jlong ptr, jboolean active,
    jint top, jint right, jint bottom, jint left, jint keyboard, jfloat scale) {
#ifdef SPINON_PLATFORM_EVENTS
  auto *a = app(ptr);
  if (!a || !a->host || scale <= 0) return 0;
  a->setPlatform(active, top / scale, right / scale, bottom / scale, left / scale, keyboard / scale);
  if (!a->mounted) return 0;
  int result = a->sendPlatform();
  if (result < 1 || !active || !a->window) return result < 0 ? -1 : 0;
  return a->draw() ? 1 : -1;
#else
  return 0;
#endif
}

extern "C" JNIEXPORT jint JNICALL
Java_dev_spinon_counter_SpinonActivity_incoming(JNIEnv *env, jclass, jlong ptr, jstring url, jboolean launch) {
#ifdef SPINON_LINKS
  auto *a = app(ptr);
  if (!a || !a->host || !url || env->GetStringUTFLength(url) > 2048) return 0;
  const char *text = env->GetStringUTFChars(url, nullptr);
  if (!text) return 0;
  auto path = AppHost::internalPath(text);
  env->ReleaseStringUTFChars(url, text);
  if (path.empty()) return 0;
  a->pendingRoute = std::move(path);
  a->initialRoute = launch;
  if (a->mounted && a->window) return a->applyRoute() && a->draw() ? 1 : -1;
#endif
  return 0;
}

extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_counter_SpinonActivity_attach(JNIEnv *env, jclass, jlong ptr, jobject surface,
                                             jint width, jint height, jfloat scale, jboolean dark) {
  auto *a = app(ptr);
  a->detach();
#ifdef SPINON_OTA_PREVIEW
  if (!a->startOta(width, height, scale, dark)) return a->result(false);
#endif
  if (!a->host || !a->observing) return a->result(false);
  a->window = ANativeWindow_fromSurface(env, surface);
  if (!a->window) return false;
  if (spinon_runtime_gpu_host_create_android(a->host, a->window, width, height, 0,
                                             a->report, sizeof(a->report))) {
#ifndef SPINON_CLI_PREVIEW
    a->result(true);
#endif
    if (a->layout(width, height, scale, dark)) return a->result(true);
  }
  // 해제 보고가 원인을 덮기 전에 기록한다. 이후 갱신에서 실패한 창을 사용하지 않는다.
  a->result(false);
  a->detach();
  return false;
}

extern "C" JNIEXPORT jint JNICALL
Java_dev_spinon_counter_SpinonActivity_actionAt(JNIEnv *, jclass, jlong ptr, jfloat x, jfloat y) {
  return app(ptr)->actionAt(x, y);
}

extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_counter_SpinonActivity_replyFile(JNIEnv *env, jclass, jlong ptr, jint code,
                                                 jstring name, jstring data) {
  const char *n = env->GetStringUTFChars(name, nullptr);
  if (!n) return false;
  const char *s = env->GetStringUTFChars(data, nullptr);
  bool ok = s && app(ptr)->replyFile(code, n, s);
  if (s) env->ReleaseStringUTFChars(data, s);
  env->ReleaseStringUTFChars(name, n);
  return app(ptr)->result(ok);
}

extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_counter_SpinonActivity_replyAction(JNIEnv *, jclass, jlong ptr, jint kind, jint status) {
  return app(ptr)->result(app(ptr)->replyAction(kind, status));
}

extern "C" JNIEXPORT jstring JNICALL
Java_dev_spinon_counter_SpinonActivity_external(JNIEnv *env, jclass, jlong ptr, jfloat x, jfloat y) {
  const char *url = app(ptr)->external(x, y);
  return url ? env->NewStringUTF(url) : nullptr;
}

extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_counter_SpinonActivity_tap(JNIEnv *, jclass, jlong ptr, jfloat x, jfloat y,
                                           jlong from, jlong to, jboolean touch) {
  return app(ptr)->result(app(ptr)->tap(x, y, from, to, touch));
}

extern "C" JNIEXPORT void JNICALL
Java_dev_spinon_counter_SpinonActivity_detach(JNIEnv *, jclass, jlong ptr) {
  app(ptr)->detach();
}

extern "C" JNIEXPORT void JNICALL
Java_dev_spinon_counter_SpinonActivity_destroy(JNIEnv *env, jclass, jlong ptr) {
  if (!ptr) return;
  auto activity = app(ptr)->activity;
  delete app(ptr);
  if (activity) env->DeleteWeakGlobalRef(activity);
}

extern "C" JNIEXPORT void JNICALL
Java_dev_spinon_counter_SpinonActivity_pauseTimers(JNIEnv *, jclass, jlong ptr, jboolean paused) {
  if (ptr) app(ptr)->pauseTimers(paused);
}

extern "C" JNIEXPORT void JNICALL
Java_dev_spinon_counter_SpinonActivity_frameEpoch(JNIEnv *, jclass, jlong ptr, jlong epoch) {
  if (ptr) app(ptr)->setFrameEpoch(epoch);
}

extern "C" JNIEXPORT void JNICALL
Java_dev_spinon_counter_SpinonActivity_framePulse(JNIEnv *, jclass, jlong ptr, jlong epoch,
                                                 jlong stamp, jlong ageUs) {
  if (ptr) app(ptr)->pulse(epoch, stamp, ageUs);
}

extern "C" JNIEXPORT jint JNICALL
Java_dev_spinon_counter_SpinonActivity_refreshDocument(JNIEnv *, jclass, jlong ptr) {
  auto *a = app(ptr);
  if (!a || !a->window) return 0;
  int state = a->refreshDocument();
  if (state) a->result(state > 0);
  return state;
}

extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_counter_SpinonActivity_sameButton(JNIEnv *, jclass, jlong ptr, jlong from,
                                                  jlong to, jfloat x, jfloat y) {
  return app(ptr)->sameButton(from, to, x, y);
}

extern "C" JNIEXPORT jbyteArray JNICALL
Java_dev_spinon_counter_SpinonActivity_controls(JNIEnv *env, jclass, jlong ptr, jlong revision) {
  const auto json = app(ptr)->controls(revision);
  if (json.empty() || json.size() > INT32_MAX) return nullptr;
  auto bytes = env->NewByteArray(static_cast<jsize>(json.size()));
  if (bytes) env->SetByteArrayRegion(bytes, 0, static_cast<jsize>(json.size()),
                                     reinterpret_cast<const jbyte *>(json.data()));
  return bytes;
}

extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_counter_SpinonActivity_systemBack(JNIEnv *, jclass, jlong ptr, jlong sequence, jlong node) {
  auto *a = app(ptr);
  return a->result(a->mounted && !spinon_runtime_gpu_host_system_back(
      a->host, sequence, node, a->timeout, a->report, sizeof(a->report)) && a->draw());
}

extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_counter_SpinonActivity_edit(JNIEnv *env, jclass, jlong ptr, jlong node,
                                            jstring text, jint anchor, jint caret,
                                            jboolean composing) {
  auto *a = app(ptr);
  auto value = env->GetStringChars(text, nullptr);
  if (!value) return false;
  bool ok = a->edit(node, value, env->GetStringLength(text), anchor, caret, composing);
  env->ReleaseStringChars(text, value);
  return a->result(ok);
}

extern "C" JNIEXPORT void JNICALL
Java_dev_spinon_counter_SpinonActivity_observeSelection(JNIEnv *env, jclass, jlong ptr, jlong sequence,
                                                       jlong node, jstring text, jint anchor, jint caret,
                                                       jboolean focused) {
  auto *a = app(ptr);
  if (!a) return;
  auto value = env->GetStringChars(text, nullptr);
  if (!value) return;
  a->observeSelection(sequence, node, value, env->GetStringLength(text), anchor, caret,
                      focused ? SPINON_SELECTION_FOCUSED : 0u);
  env->ReleaseStringChars(text, value);
}

extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_counter_SpinonActivity_drag(JNIEnv *, jclass, jlong ptr, jfloat x, jfloat y,
                                           jint dx, jint dy, jboolean start) {
  auto *a = app(ptr);
  const bool ok = a->drag(x, y, dx, dy, start);
  if (!ok) a->result(false);
  return ok;
}

extern "C" JNIEXPORT jint JNICALL
Java_dev_spinon_counter_SpinonActivity_coast(JNIEnv *, jclass, jlong ptr, jdouble velocity,
                                            jdouble from, jdouble to) {
  auto *a = app(ptr);
  const int state = a->coast(velocity, from, to);
  if (state <= 0) a->result(state == 0);
  return state;
}

#ifdef SPINON_CLI_PREVIEW
extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_counter_SpinonActivity_picking(JNIEnv *, jclass) {
  return kPick;
}
#endif

extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_counter_SpinonActivity_preview(JNIEnv *, jclass) {
#ifdef SPINON_CLI_PREVIEW
  return true;
#else
  return false;
#endif
}

#ifdef SPINON_CLI_PREVIEW
extern "C" JNIEXPORT jint JNICALL
Java_dev_spinon_counter_SpinonActivity_updateStyle(JNIEnv *, jclass, jlong ptr) {
  return app(ptr)->updateStyle();
}

extern "C" JNIEXPORT jbyteArray JNICALL
Java_dev_spinon_counter_SpinonActivity_readIssue(JNIEnv *env, jclass) {
  auto text = spinon_preview::ReadIssue();
  if (text.empty()) return nullptr;
  auto bytes = env->NewByteArray(static_cast<jsize>(text.size()));
  if (bytes) env->SetByteArrayRegion(bytes, 0, static_cast<jsize>(text.size()),
                                     reinterpret_cast<const jbyte *>(text.data()));
  return bytes;
}
#endif
