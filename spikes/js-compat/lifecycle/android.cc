#include <jni.h>
#include "lifecycle.h"

static TimerLifecycle lifecycle;

extern "C" JNIEXPORT jstring JNICALL
Java_dev_spinon_j02_TimerActivity_step(JNIEnv *env, jclass, jboolean active) {
  return env->NewStringUTF(lifecycle.Step(active == JNI_TRUE));
}

extern "C" JNIEXPORT jint JNICALL
Java_dev_spinon_j02_TimerActivity_frame(JNIEnv *, jclass, jlong epoch, jlong id, jlong age) {
  return lifecycle.Submit(epoch, id, age);
}

extern "C" JNIEXPORT jboolean JNICALL
Java_dev_spinon_j02_TimerActivity_verify(JNIEnv *, jclass, jint index) {
  return lifecycle.Verify(index);
}
