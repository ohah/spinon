#pragma once

#include "spinon_module.h"
#include <condition_variable>
#include <cstdint>
#include <deque>
#include <map>
#include <memory>
#include <mutex>
#include <pthread.h>
#include <utility>

namespace spinon_module {
inline constexpr size_t max_bytes = 65536;

// V8에 접근하는 스레드만 요청을 추가하고 결과를 가져간다.
// 작업 스레드는 복사한 문자열과 취소 플래그만 공유한다.
class Worker {
  struct Job {
    std::string method;
    std::string input;
    std::atomic_bool cancelled{false};
    std::string response;
  };
  using Handle = std::shared_ptr<Job>;
  std::mutex mutex;
  std::condition_variable changed;
  std::map<uint32_t, Handle> pending;
  std::deque<Handle> waiting;
  uint32_t sequence = 0;
  bool closing = false, started = false;
  pthread_t thread{};

  static void *start(void *data) {
    static_cast<Worker *>(data)->loop();
    return nullptr;
  }

  void loop() {
    std::unique_lock lock(mutex);
    while (true) {
      changed.wait(lock, [&] { return closing || !waiting.empty(); });
      if (closing) return;
      Handle job = std::move(waiting.front());
      waiting.pop_front();
      lock.unlock();
      std::string response;
      try {
        if (!job->cancelled.load()) {
          Result result = run(job->method, job->input, job->cancelled);
          if (!result.ok) response = "E";
          else if (result.value.size() > max_bytes) response = "L";
          else response = "S" + result.value;
        }
      } catch (...) {
        response = "E";
      }
      lock.lock();
      if (!job->cancelled.load()) job->response = std::move(response);
    }
  }

public:
  Worker() = default;
  Worker(const Worker &) = delete;
  Worker &operator=(const Worker &) = delete;
  ~Worker() {
    if (!started) return;
    {
      std::lock_guard lock(mutex);
      closing = true;
      for (auto &[id, job] : pending) job->cancelled.store(true);
      waiting.clear();
    }
    changed.notify_one();
    pthread_join(thread, nullptr);
  }

  uint32_t submit(std::string method, std::string input) {
    std::lock_guard lock(mutex);
    if (input.size() > max_bytes || method.empty() || method.size() > 48 ||
        pending.size() >= 16 || sequence == UINT32_MAX) return 0;
    if (!started) {
      if (pthread_create(&thread, nullptr, start, this) != 0) return 0;
      started = true;
    }
    auto job = std::make_shared<Job>();
    job->method = std::move(method);
    job->input = std::move(input);
    pending.emplace(++sequence, job);
    waiting.push_back(std::move(job));
    changed.notify_one();
    return sequence;
  }

  void cancel(uint32_t id) {
    std::lock_guard lock(mutex);
    auto it = pending.find(id);
    if (it == pending.end()) return;
    it->second->cancelled.store(true);
    std::erase(waiting, it->second);
    pending.erase(it);
  }

  std::string take(uint32_t id) {
    std::lock_guard lock(mutex);
    auto it = pending.find(id);
    if (it == pending.end()) return "E";
    if (it->second->response.empty()) return {};
    std::string result = std::move(it->second->response);
    pending.erase(it);
    return result;
  }
};
}
