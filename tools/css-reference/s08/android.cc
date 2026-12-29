#include <android/native_window_jni.h>
#include <memory>
#include "block.h"

struct AndroidBlock : Block {
  ANativeWindow *window = nullptr;
  bool attached = false;
};

extern "C" JNIEXPORT jlong JNICALL
Java_dev_spinon_counter_SpinonActivity_draw(JNIEnv *env, jclass, jobject surface, jint scale, jint fontCase) {
  if (scale != 1 && scale != 2) return 0;
  auto app = std::make_unique<AndroidBlock>();
  app->window = ANativeWindow_fromSurface(env, surface);
  if (!app->window) return 0;
  if (app->record("host", app->host ? 0 : -1)) {
    app->attached = spinon_runtime_gpu_host_create_android(
      app->host, app->window, 320 * scale, 240 * scale, 0, app->buf, sizeof(app->buf)) != nullptr;
    if (app->record("attach", app->attached ? 0 : -1) && app->render(scale, fontCase)) app->trace += "ok\n";
  }
  return reinterpret_cast<jlong>(app.release());
}

// PixelCopy가 끝날 때까지 표면과 렌더러를 유지한다. draw와 같은 작업자에서 한 번만 호출한다.
extern "C" JNIEXPORT jstring JNICALL
Java_dev_spinon_counter_SpinonActivity_release(JNIEnv *env, jclass, jlong ptr) {
  std::unique_ptr<AndroidBlock> app(reinterpret_cast<AndroidBlock *>(ptr));
  if (!app) return nullptr;
  if (app->attached) {
    app->record("detach", spinon_runtime_gpu_host_destroy_renderer(app->host, app->buf, sizeof(app->buf)));
  }
  ANativeWindow_release(app->window);
  return env->NewStringUTF(app->trace.c_str());
}
