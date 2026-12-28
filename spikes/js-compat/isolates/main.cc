#include "spinon_v8.h"
#include <array>
#include <atomic>
#include <chrono>
#include <condition_variable>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <deque>
#include <functional>
#include <mutex>
#include <optional>
#include <thread>
#if defined(__APPLE__)
#include <mach/mach.h>
#else
#include <unistd.h>
#endif

using namespace std::chrono_literals;
using Clock = std::chrono::steady_clock;
using Number = unsigned long long;
static const auto start = Clock::now();
static Number now() {
  return std::chrono::duration_cast<std::chrono::microseconds>(Clock::now() - start).count();
}
static void require(bool ok, const char *reason) {
  if (!ok) {
    std::fprintf(stderr, "%s\n", reason);
    std::_Exit(1);
  }
}

static Number resident() {
#if defined(__APPLE__)
  mach_task_basic_info_data_t info{};
  mach_msg_type_number_t count = MACH_TASK_BASIC_INFO_COUNT;
  require(task_info(mach_task_self(), MACH_TASK_BASIC_INFO,
          reinterpret_cast<task_info_t>(&info), &count) == KERN_SUCCESS, "상주 바이트 조회 실패");
  return info.resident_size;
#else
  Number pages = 0;
  auto *file = std::fopen("/proc/self/statm", "r");
  long size = sysconf(_SC_PAGESIZE);
  require(file && std::fscanf(file, "%*u %llu", &pages) == 1 && size > 0, "상주 페이지 조회 실패");
  std::fclose(file);
  return pages * size;
#endif
}

// 실험 전용이다. 소유자는 자신의 두 대기열에서 한 작업씩 번갈아 꺼낸다.
class Owner {
  using Job = std::function<void()>;
  std::array<std::deque<Job>, 2> pending;
  std::mutex lock;
  std::condition_variable change;
  bool stopped = false, active = false, paused = true;
  std::thread worker;
  bool empty() const { return pending[0].empty() && pending[1].empty(); }
  void run() {
    std::unique_lock guard(lock);
    size_t turn = 0;
    for (;;) {
      change.wait(guard, [&]{ return stopped || (!paused && !empty()); });
      if (stopped) return;
      if (pending[turn].empty()) turn ^= 1;
      auto &queue = pending[turn];
      Job job = std::move(queue.front());
      queue.pop_front();
      turn ^= 1;
      active = true;
      guard.unlock();
      job();
      guard.lock();
      active = false;
      change.notify_all();
    }
  }
 public:
  Owner() : worker([this]{ run(); }) {}
  void add(size_t index, Job job) {
    std::lock_guard guard(lock);
    pending[index].push_back(std::move(job));
    change.notify_all();
  }
  void begin() {
    std::lock_guard guard(lock);
    paused = false;
    change.notify_all();
  }
  void drain() {
    std::unique_lock guard(lock);
    require(change.wait_for(guard, 8s, [&]{ return !active && empty(); }), "작업 시간 초과");
  }
  ~Owner() {
    {
      std::lock_guard guard(lock);
      require(!active && empty(), "종료 중 남은 작업");
      stopped = true;
      change.notify_all();
    }
    worker.join();
  }
};

struct Event {
  Number owner, time;
  int value;
  char label;
};
static std::array<Event, 38> events;
static std::atomic<size_t> cursor{0};
static std::atomic<bool> entered{false};

struct Instance {
  SpinonV8Runtime *runtime = nullptr;
  Number owner = 0, freed = 0;
  static void callback(void *data, int32_t value, const char *tag) {
    auto &self = *static_cast<Instance *>(data);
    Number thread = spinon_v8_current_thread_id();
    size_t i = cursor.fetch_add(1);
    require(thread == self.owner && i < events.size() && tag && std::strlen(tag) == 1,
            "콜백 소유권 또는 개수 오류");
    events[i] = {thread, now(), value, tag[0]};
    if (value == 17 && tag[0] == 'A') entered = true;
  }
  void open(const char *init) {
    owner = spinon_v8_current_thread_id();
    runtime = spinon_v8_runtime_new(callback, nullptr, nullptr, nullptr, nullptr, this, nullptr);
    require(runtime, "Isolate 생성 실패");
    eval(init);
  }
  void eval(const char *js) {
    require(spinon_v8_current_thread_id() == owner &&
            spinon_v8_runtime_eval(runtime, js) == 0, "소유 스레드의 평가 실패");
  }
  void tick() { eval("spinon.createNode(++n, name)"); }
  void close() {
    freed = spinon_v8_current_thread_id();
    require(freed == owner, "해제 스레드 오류");
    spinon_v8_runtime_free(runtime);
    runtime = nullptr;
  }
};

int main(int argc, char **argv) {
  if (argc != 2) return 2;
  const bool shared = std::strcmp(argv[1], "shared") == 0;
  if (!shared && std::strcmp(argv[1], "dedicated") != 0) return 2;
  const Number control = spinon_v8_current_thread_id(), initial = resident();
  Number loaded, queued, cancel, returned = 0, finished = 0;
  Instance a, b, fresh;
  int status = 0, terminated = 0;
  {
    Owner first;
    std::optional<Owner> second;
    Owner &other = shared ? first : second.emplace();
    auto drain = [&]{ first.drain(); if (!shared) other.drain(); };
    first.add(0, [&]{ a.open("let name='A', n=0"); });
    other.add(1, [&]{ b.open("let name='B', n=0"); });
    for (int i=0; i<16; ++i) {
      first.add(0, [&]{ a.tick(); });
      other.add(1, [&]{ b.tick(); });
    }
    first.begin();
    if (!shared) other.begin();
    drain();
    loaded = resident();
    first.add(0, [&]{
      require(spinon_v8_current_thread_id() == a.owner, "긴 작업 소유자 변경");
      status = spinon_v8_runtime_eval(a.runtime,
          "spinon.createNode(++n, name);for(let end=Date.now()+5000;Date.now()<end;){}");
      returned = now();
      terminated = spinon_v8_runtime_was_terminated(a.runtime);
      spinon_v8_runtime_cancel_termination(a.runtime);
    });
    auto deadline = Clock::now() + 3s;
    while (!entered && Clock::now() < deadline) std::this_thread::sleep_for(100us);
    require(entered, "긴 작업 시작 신호 누락");
    queued = now();
    other.add(1, [&]{ b.tick(); finished = now(); });
    std::this_thread::sleep_for(120ms);
    cancel = now();
    // 제어 스레드에서는 종료 요청만 한다. 해제는 두 작업이 반환한 뒤에만 예약한다.
    spinon_v8_runtime_terminate(a.runtime);
    drain();
    require(status == -1 && terminated == 1, "긴 작업 취소 실패");
    first.add(0, [&]{ a.tick(); a.close(); });
    drain();
    other.add(1, [&]{ b.tick(); });
    drain();
    first.add(0, [&]{
      fresh.open("if(typeof n!=='undefined')throw Error();let name='C';globalThis.n=0");
      fresh.tick();
      fresh.close();
    });
    drain();
    other.add(1, [&]{ b.tick(); b.close(); });
    drain();
  }
  require(cursor == events.size(), "콜백 수 불일치");
  Number final = resident();
  std::printf("{\"mode\":\"%s\",\"control\":%llu,\"owners\":[%llu,%llu,%llu],"
      "\"freed\":[%llu,%llu,%llu],\"rss\":[%llu,%llu,%llu],\"queued\":%llu,"
      "\"cancel\":%llu,\"returned\":%llu,\"finished\":%llu,\"status\":%d,"
      "\"terminated\":%d,\"events\":[", argv[1], control, a.owner, b.owner, fresh.owner,
      a.freed, b.freed, fresh.freed, initial, loaded, final, queued, cancel, returned,
      finished, status, terminated);
  for (size_t i=0; i<events.size(); ++i) {
    const auto &e = events[i];
    std::printf("%s[\"%c\",%d,%llu,%llu]", i?",":"", e.label, e.value, e.owner, e.time);
  }
  std::puts("]}");
}
