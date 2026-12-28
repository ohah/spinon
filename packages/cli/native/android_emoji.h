#pragma once

#include <jni.h>
#include <mutex>
#include "spinon_ffi.h"

// Activity 인스턴스를 보관하지 않는다. 클래스와 정적 함수만 프로세스 수명 동안 사용한다.
namespace spinon_emoji {
static JavaVM *vm;
static jclass owner;
static jmethodID paint;

static int32_t draw(const uint16_t *text, size_t units, float size, uint32_t side,
                    uint32_t x, uint32_t baseline, uint32_t *argb) {
  if (!text || !argb || !units || units > 128 || !side || side > 1024) return 0;
  JNIEnv *env = nullptr;
  const jint status = vm->GetEnv(reinterpret_cast<void **>(&env), JNI_VERSION_1_6);
  if (status == JNI_EDETACHED) {
    if (vm->AttachCurrentThread(&env, nullptr) != JNI_OK) return 0;
  } else if (status != JNI_OK || env->ExceptionCheck()) return 0;
  bool ok = false;
  if (env->PushLocalFrame(4) == JNI_OK) {
    if (auto value = env->NewString(text, static_cast<jsize>(units))) {
      auto pixels = static_cast<jintArray>(env->CallStaticObjectMethod(
          owner, paint, value, size, jint(side), jint(x), jint(baseline)));
      const jsize count = static_cast<jsize>(side * side);
      if (!env->ExceptionCheck() && pixels && env->GetArrayLength(pixels) == count) {
        env->GetIntArrayRegion(pixels, 0, count, reinterpret_cast<jint *>(argb));
        ok = !env->ExceptionCheck();
      }
    }
    env->PopLocalFrame(nullptr);
  }
  if (env->ExceptionCheck()) env->ExceptionClear();
  if (status == JNI_EDETACHED) vm->DetachCurrentThread();
  return ok ? 1 : 0;
}

static void install(JNIEnv *env) {
  static std::once_flag flag;
  std::call_once(flag, [=] {
    if (env->GetJavaVM(&vm) != JNI_OK) return;
    jclass local = env->FindClass("dev/spinon/counter/SpinonEmoji");
    if (!local) return;
    paint = env->GetStaticMethodID(local, "paintEmoji", "(Ljava/lang/String;FIII)[I");
    if (paint) owner = static_cast<jclass>(env->NewGlobalRef(local));
    env->DeleteLocalRef(local);
    if (owner && !spinon_runtime_gpu_install_emoji_painter(draw)) {
      env->DeleteGlobalRef(owner);
      owner = nullptr;
    }
  });
}
}  // namespace spinon_emoji
