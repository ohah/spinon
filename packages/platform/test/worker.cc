#include "spinon_module_worker.h"
#include <cassert>
#include <chrono>
#include <iostream>
#include <thread>

using namespace std::chrono_literals;
static std::atomic_int begun{}, cancelled{}, echoed{};
static std::thread::id owner;

spinon_module::Result spinon_module::run(std::string_view method, std::string_view input,
                                         const std::atomic_bool &stop) {
  assert(owner != std::this_thread::get_id());
  if (method == "hold") {
    begun++;
    while (!stop.load()) std::this_thread::sleep_for(1ms);
    cancelled++;
    return {false, {}};
  }
  if (method == "fail") throw 1;
  if (method == "large") return {true,std::string(65537,'x')};
  echoed++;
  return {true, std::string(input)};
}

static std::string wait(spinon_module::Worker &worker, uint32_t id) {
  for (int i = 0; i < 1000; i++) {
    auto value = worker.take(id);
    if (!value.empty()) return value;
    std::this_thread::sleep_for(1ms);
  }
  assert(false);
  return {};
}

int main() {
  owner = std::this_thread::get_id();
  {
    spinon_module::Worker worker;
    assert(!worker.submit("format",std::string(65537, 'x')));
    auto first = worker.submit("hold","");
    for (int i = 0; i < 1000 && !begun; i++) std::this_thread::sleep_for(1ms);
    assert(begun == 1 && worker.take(first).empty());
    for (int i = 0; i < 15; i++) assert(worker.submit("format","x"));
    assert(!worker.submit("format","full"));
    worker.cancel(2);
    for (int i = 0; i < 1000; ++i) {
      auto ticket = worker.submit("format","y");
      assert(ticket > 16);
      worker.cancel(ticket);
      assert(worker.take(ticket) == "E");
    }
    worker.cancel(first);
    for (int i = 3; i <= 16; ++i) {
      assert(wait(worker,i) == "Sx");
      assert(worker.take(i) == "E");
    }
    assert(cancelled == 1 && echoed == 14);
    assert(wait(worker,worker.submit("fail","")) == "E");
    assert(wait(worker,worker.submit("large","")) == "L");
    std::string text(65536,0);
    assert(wait(worker,worker.submit("format",text)) == "S" + text);
    worker.submit("hold","");
    for (int i = 0; i < 1000 && begun < 2; i++) std::this_thread::sleep_for(1ms);
    assert(begun == 2);
    worker.submit("format","pending");
  }
  assert(cancelled == 2 && echoed == 15);
  std::cout << "입력 경계, 대기열, 취소, 재사용, 예외, 종료 확인\n";
}
