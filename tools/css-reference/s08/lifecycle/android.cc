#include <android/native_window_jni.h>
#include "life.h"

struct ActivityHost : Life {
  ANativeWindow *window = nullptr;
};

extern "C" JNIEXPORT jlong JNICALL
Java_dev_spinon_counter_SpinonActivity_create(JNIEnv *, jclass, jint scale) {
  auto *app = new ActivityHost();
  app->begin(scale);
  return reinterpret_cast<jlong>(app);
}

extern "C" JNIEXPORT jstring JNICALL
Java_dev_spinon_counter_SpinonActivity_attach(JNIEnv *env, jclass, jlong ptr, jobject surface) {
  auto *app = reinterpret_cast<ActivityHost *>(ptr);
  if (!app->host || app->window) return nullptr;
  app->window = ANativeWindow_fromSurface(env, surface);
  if (!app->window) return nullptr;
  auto ok = spinon_runtime_gpu_host_create_android(app->host, app->window, 320 * app->scale,
      240 * app->scale, 0, app->buf, sizeof(app->buf));
  if (app->record("attach",ok ? 0 : -1) && app->invalidSize()) app->present();
  return env->NewStringUTF(app->trace.c_str());
}

extern "C" JNIEXPORT jstring JNICALL
Java_dev_spinon_counter_SpinonActivity_detach(JNIEnv *env, jclass, jlong ptr) {
  auto *app = reinterpret_cast<ActivityHost *>(ptr);
  if (app->window) {
    app->detach();
    ANativeWindow_release(app->window);
    app->window = nullptr;
  }
  return env->NewStringUTF(app->trace.c_str());
}

extern "C" JNIEXPORT void JNICALL
Java_dev_spinon_counter_SpinonActivity_release(JNIEnv *, jclass, jlong ptr) {
  delete reinterpret_cast<ActivityHost *>(ptr);
}
