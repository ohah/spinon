#include <jni.h>
#include "lifecycle.h"

extern "C" JNIEXPORT jstring JNICALL
Java_dev_spinon_j02_TimerActivity_step(JNIEnv *env, jclass, jboolean active) {
  static TimerLifecycle lifecycle;
  return env->NewStringUTF(lifecycle.Step(active == JNI_TRUE));
}
