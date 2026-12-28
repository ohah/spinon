#include "spinon_ffi.h"
#include <atomic>
#include <chrono>
#include <cstdio>
#include <memory>
#include <string>
#include <thread>

// GPU 없이 문서 변경 알림과 스크롤 처리의 순서를 고정한다.
static bool run(int size, int expected) {
  constexpr char html[] = R"(<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>body{margin:0}div{height:2000px}</style></head><body><main id="app"><div id="list" data-spinon-viewport=""></div></main></body></html>)";
  char buf[8192] = {};
  std::atomic<int> changes{0};
  auto *host = spinon_runtime_gpu_host_new_app(reinterpret_cast<const uint8_t *>(html),
                                              sizeof(html)-1, buf, sizeof(buf));
  if (!host) return false;
  std::unique_ptr<SpinonRuntimeGpuHost, decltype(&spinon_runtime_gpu_host_free)>
      owner(host, spinon_runtime_gpu_host_free);
  auto result = [&](const char *stage, int value) {
    std::printf("%d %s %d\n", size, stage, value);
    return value == 0;
  };
  if (!result("environment", spinon_runtime_gpu_host_set_environment(
      host, 320, 480, 1, 0, 5000, buf, sizeof(buf)))) return false;
  if (!result("watch", spinon_runtime_gpu_host_watch_document(host,
      [](void *p) { static_cast<std::atomic<int> *>(p)->fetch_add(1); }, &changes))) return false;
  auto eval = [&](const std::string &source) {
    return spinon_runtime_gpu_host_eval(host,source.c_str(),5000,buf,sizeof(buf));
  };
  if (!result("start",eval(R"(
    globalThis.rows = [];
    globalThis.list = document.getElementById("list");
    const {claimRenderer,readDocument} = spinon.__internal;
    const commit=claimRenderer();
    function child(parent,tag){
      for(let i=0; i<readDocument(3,parent,0,'').value; i++){
        const id=readDocument(4,parent,i,'').value;
        if(readDocument(1,id,0,'').text.toLowerCase()===tag)return id;
      }
      throw Error('목록 없음');
    }
    const item=child(child(child(child(0,'html'),'body'),'main'),'div');
    const set=(name,value)=>commit([{type:'setAttribute',node:item,name,value}]);
    spinon.onEvent((node, top, height) => {
      rows.push([node,top,height]);
      set("class","touched");
    });
    setTimeout(()=>set("style","height:)" + std::to_string(size) + R"(px"),80);
  )"))) return false;
  const auto end = std::chrono::steady_clock::now() + std::chrono::seconds(4);
  while (!changes.load() && std::chrono::steady_clock::now() < end)
    std::this_thread::sleep_for(std::chrono::milliseconds(1));
  if (!changes.load()) return false;
  auto position = [&](int delta,int y,int limit) {
    SpinonScroll scroll{};
    if (spinon_runtime_gpu_host_scroll_by(host,0,0,delta,&scroll)) return false;
    std::printf("%d scroll %d %d\n",size,scroll.y,scroll.end_y);
    return scroll.y == y && scroll.end_y == limit;
  };
  if (!position(400,400,1520)) return false;
  if (!result("sync",spinon_runtime_gpu_host_sync_viewport(host,5000,buf,sizeof(buf)))) return false;
  if (!position(0,expected,size-480)) return false;
  if (!result("refresh",spinon_runtime_gpu_host_refresh_document(host,5000,buf,sizeof(buf)))) return false;
  return result("once",eval("if(JSON.stringify(rows)!=='[[0," + std::to_string(expected) +
      ",480]]'||list.className!=='touched') throw Error('상태 불일치')"));
}

int main() {
  return run(600,120) && run(2400,400) ? 0 : 1;
}
