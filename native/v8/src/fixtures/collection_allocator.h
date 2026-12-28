#pragma once
#if !defined(SPINON_ENABLE_S03_DOM_GC_FIXTURE) || !SPINON_ENABLE_S03_DOM_GC_FIXTURE
#error "회수 실패 검사는 S03 전용 빌드에서만 사용할 수 있습니다"
#endif

#include <cstdint>
#include <memory>
#include <new>
#include <utility>
#include <vector>

namespace spinon_fixture {
// 제어 변수는 프로세스나 스레드가 아니라 각 Isolate의 시험용 벡터에 연결한다.
template<class T>
struct CollectionAllocator {
  using value_type = T;
  bool *reject;

  explicit CollectionAllocator(bool *flag) noexcept : reject(flag) {}
  template<class U>
  CollectionAllocator(const CollectionAllocator<U> &other) noexcept : reject(other.reject) {}
  template<class U>
  bool operator==(const CollectionAllocator<U> &other) const noexcept {
    return reject == other.reject;
  }

  T *allocate(std::size_t size) {
    if (std::exchange(*reject, false)) throw std::bad_alloc();
    return std::allocator<T>{}.allocate(size);
  }

  void deallocate(T *data, std::size_t size) noexcept {
    std::allocator<T>{}.deallocate(data, size);
  }
};

using IdAllocator = CollectionAllocator<int32_t>;
using Ids = std::vector<int32_t, IdAllocator>;

// 할당이 필요 없거나 중간에 반환하더라도 다음 검사로 실패 요청을 넘기지 않는다.
struct ResetAfterScan {
  bool &roots, &reclaimed;
  ~ResetAfterScan() {
    roots = false;
    reclaimed = false;
  }
};
}  // namespace spinon_fixture
