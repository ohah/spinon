#include <android/log.h>
#include <android/native_window_jni.h>
#include <jni.h>
#include "app.h"

struct AndroidHost : AppHost {
  ANativeWindow *window = nullptr;
  void detach() {
    if (!window) return;
    spinon_runtime_gpu_host_destroy_renderer(host, report, sizeof(report));
    ANativeWindow_release(window);
    window = nullptr;
  }
  ~AndroidHost() { detach(); }
  bool result(bool ok) {
    __android_log_print(ok ? ANDROID_LOG_INFO : ANDROID_LOG_ERROR, "SpinonDocument", "%s", report);
    return ok;
  }
};

static AndroidHost *app(jlong ptr) { return reinterpret_cast<AndroidHost *>(ptr); }

extern "C" JNIEXPORT jlong JNICALL
Java_dev_spinon_counter_SpinonActivity_create(JNIEnv *, jclass) {
  return reinterpret_cast<jlong>(new AndroidHost());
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
  a->result(true);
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
