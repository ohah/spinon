#include <jni.h>
#include "host.h"
#include "scene.h"

static CounterHost *Host(jlong id) { return reinterpret_cast<CounterHost *>(id); }

static jintArray Draw(JNIEnv *env, CounterHost *host) {
  auto frame = host->frame();
  std::vector<jint> data{int(frame.frame), int(frame.width), int(frame.height)};
  for (Box box : Scene(frame))
    data.insert(data.end(), {box.x, box.y, box.w, box.h, box.rgb});
  jintArray out = env->NewIntArray(data.size());
  if (out) env->SetIntArrayRegion(out, 0, data.size(), data.data());
  return out;
}

extern "C" JNIEXPORT jlong JNICALL
Java_dev_spinon_counter_CounterActivity_create(JNIEnv *env, jclass, jstring dir) {
  const char *path = env->GetStringUTFChars(dir, nullptr);
  if (!path) return 0;
  auto *host = new CounterHost(path);
  env->ReleaseStringUTFChars(dir, path);
  return reinterpret_cast<jlong>(host);
}

extern "C" JNIEXPORT jintArray JNICALL
Java_dev_spinon_counter_CounterActivity_surface(JNIEnv *env, jclass, jlong id, jint w, jint h) {
  return Host(id)->Surface(w, h) ? Draw(env, Host(id)) : nullptr;
}

extern "C" JNIEXPORT jintArray JNICALL
Java_dev_spinon_counter_CounterActivity_tap(JNIEnv *env, jclass, jlong id, jint frame, jfloat x, jfloat y) {
  return Host(id)->Tap(frame, x, y) ? Draw(env, Host(id)) : nullptr;
}

extern "C" JNIEXPORT void JNICALL
Java_dev_spinon_counter_CounterActivity_press(JNIEnv *, jclass, jlong id, jint frame) {
  Host(id)->Press(frame);
}

extern "C" JNIEXPORT jintArray JNICALL
Java_dev_spinon_counter_CounterActivity_check(JNIEnv *env, jclass, jlong id) {
  if (!Host(id)->CheckProof()) return nullptr;
  auto f = Host(id)->frame();
  jint data[] = {int(f.frame), int(f.x), int(f.y), int(f.w), int(f.h), int(f.value)};
  jintArray out = env->NewIntArray(6);
  if (out) env->SetIntArrayRegion(out, 0, 6, data);
  return out;
}

extern "C" JNIEXPORT jintArray JNICALL
Java_dev_spinon_counter_CounterActivity_activate(JNIEnv *env, jclass, jlong id, jint frame) {
  return Host(id)->Activate(frame) ? Draw(env, Host(id)) : nullptr;
}

extern "C" JNIEXPORT void JNICALL
Java_dev_spinon_counter_CounterActivity_pauseSession(JNIEnv *, jclass, jlong id) { Host(id)->Pause(); }

extern "C" JNIEXPORT void JNICALL
Java_dev_spinon_counter_CounterActivity_destroy(JNIEnv *, jclass, jlong id) { delete Host(id); }
