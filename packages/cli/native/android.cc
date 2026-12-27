#include <android/log.h>
#include <android/native_window_jni.h>
#include <jni.h>
#include "app.h"

struct AndroidHost : AppHost {
  using AppHost::AppHost;
  ANativeWindow *window = nullptr;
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
Java_dev_spinon_counter_SpinonActivity_create(JNIEnv *env, jclass, jstring directory) {
  const char *path = env->GetStringUTFChars(directory, nullptr);
  if (!path) return 0;
  auto *host = new AndroidHost(path);
  env->ReleaseStringUTFChars(directory, path);
  return reinterpret_cast<jlong>(host);
}

extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_counter_SpinonActivity_attach(JNIEnv *env, jclass, jlong ptr, jobject surface,
                                             jint width, jint height, jfloat scale, jboolean dark) {
  auto *a = app(ptr);
  a->detach();
  if (!a->host) return a->result(false);
  a->window = ANativeWindow_fromSurface(env, surface);
  if (!a->window) return false;
  if (!spinon_runtime_gpu_host_create_android(a->host, a->window, width, height, 0,
                                              a->report, sizeof(a->report))) return a->result(false);
#ifndef SPINON_CLI_PREVIEW
  a->result(true);
#endif
  return a->result(a->layout(width, height, scale, dark));
}

extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_counter_SpinonActivity_tap(JNIEnv *, jclass, jlong ptr, jfloat x, jfloat y) {
  return app(ptr)->result(app(ptr)->tap(x, y));
}

extern "C" JNIEXPORT void JNICALL
Java_dev_spinon_counter_SpinonActivity_detach(JNIEnv *, jclass, jlong ptr) {
  app(ptr)->detach();
}

extern "C" JNIEXPORT void JNICALL
Java_dev_spinon_counter_SpinonActivity_destroy(JNIEnv *, jclass, jlong ptr) {
  delete app(ptr);
}

extern "C" JNIEXPORT jbyteArray JNICALL
Java_dev_spinon_counter_SpinonActivity_controls(JNIEnv *env, jclass, jlong ptr) {
  const auto json = app(ptr)->controls();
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
Java_dev_spinon_counter_SpinonActivity_edit(JNIEnv *env, jclass, jlong ptr, jlong node, jstring text) {
  auto *a = app(ptr);
  auto value = env->GetStringChars(text, nullptr);
  if (!value) return false;
  bool ok = a->edit(node, value, env->GetStringLength(text));
  env->ReleaseStringChars(text, value);
  return a->result(ok);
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
