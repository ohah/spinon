#pragma once

#include <cstdint>
#include <map>
#include <v8.h>

// V8의 일반 할당자와 분리해 본문으로 보관하는 버퍼와 폼만 센다.
// 모든 변경과 약한 참조의 정리는 세션 소유 스레드에서 수행한다.
class SpinonBodyPool {
 public:
  static void Resize(const v8::FunctionCallbackInfo<v8::Value> &args) {
    if (args.Length() != 3 || !args[0]->IsObject() ||
        !args[1]->IsUint32() || !args[2]->IsUint32()) return;
    auto *isolate = args.GetIsolate();
    auto *pool = static_cast<SpinonBodyPool *>(
        args.Data().As<v8::External>()->Value(v8::kExternalPointerTypeTagDefault));
    auto owner = args[0].As<v8::Object>();
    uint32_t id = args[1].As<v8::Uint32>()->Value();
    uint32_t size = args[2].As<v8::Uint32>()->Value();
    if (id) {
      auto found = pool->slots_.find(id);
      if (found == pool->slots_.end() || found->second.handle != owner) return;
      uint32_t other = pool->used_ - found->second.size;
      if (size > kBytes - other) return;
      pool->used_ = other + size;
      if (size) {
        found->second.size = size;
      } else {
        pool->slots_.erase(found);
        id = 0;
      }
    } else if (size) {
      if (size > kBytes - pool->used_ || pool->slots_.size() >= kSlots) return;
      do {
        id = ++pool->next_;
      } while (!id || pool->slots_.count(id));
      auto &slot = pool->slots_[id];
      slot.pool = pool;
      slot.id = id;
      slot.size = size;
      pool->used_ += size;
      slot.handle.Reset(isolate, owner);
      slot.handle.SetWeak(&slot, Collected, v8::WeakCallbackType::kParameter);
    }
    args.GetReturnValue().Set(id);
  }

  void Clear() {
    slots_.clear();
    used_ = 0;
  }

 private:
  struct Slot {
    SpinonBodyPool *pool;
    uint32_t id;
    uint32_t size;
    v8::Global<v8::Object> handle;
  };
  static void Collected(const v8::WeakCallbackInfo<Slot> &info) {
    Slot *slot = info.GetParameter();
    slot->handle.Reset();
    auto *pool = slot->pool;
    uint32_t id = slot->id;
    pool->used_ -= slot->size;
    pool->slots_.erase(id);
  }

  static constexpr uint32_t kBytes = 64 * 1024 * 1024;
  static constexpr uint32_t kSlots = 65536;
  uint32_t used_ = 0;
  uint32_t next_ = 0;
  std::map<uint32_t, Slot> slots_;
};
