#pragma once

#include "spinon_ffi.h"
#if defined(__APPLE__) && TARGET_OS_IOS && defined(__OBJC__)
#include "ios_emoji.h"
#endif
#include "renderer.inc"
#include "momentum.h"
#include <cmath>
#include <cstdio>
#include <string>
#include <functional>
#include <utility>
#ifdef SPINON_CLI_PREVIEW
#include "document_preview.h"
#ifdef SPINON_CLI_FRAME_PROBE
#include "tap_frames.h"
#endif
#include <chrono>
#endif

// render 큐에서만 접근한다. 표면이 바뀌어도 같은 세션을 유지한다.
struct AppHost {
  static constexpr uint64_t timeout = 5000;
  char report[16384] = {};
  SpinonRuntimeGpuHost *host = nullptr;
  bool mounted = false;
#ifdef SPINON_CLI_FRAME_PROBE
  spinon_preview::TapFrames frames;
#endif
#ifdef SPINON_PLATFORM_EVENTS
  // JS를 처음 실행하기 전에 최신 값을 설치한다. 이후에는 바뀐 값만 보낸다.
  std::string platformState, delivered;
  void setPlatform(bool active, double top, double right, double bottom, double left, double keyboard) {
#ifdef __ANDROID__
    std::string row = "[1,'android',";
#else
    std::string row = "[1,'ios',";
#endif
    row += active ? "true" : "false";
    for (double edge : {top, right, bottom, left, keyboard}) {
      if (!std::isfinite(edge) || edge < 0 || edge > 100000) return;
      row += "," + std::to_string(std::lround(edge * 1000));
    }
    platformState = row + "]";
  }

  int sendPlatform() {
    if (platformState.empty() || platformState == delivered) return 0;
    const std::string script = "globalThis[Symbol.for('spinon.platform.state')]=Object.freeze(" +
        platformState + ");globalThis[Symbol.for('spinon.platform.notify')]?.()";
    if (!host || spinon_runtime_gpu_host_eval(host, script.c_str(), timeout, report, sizeof(report))) return -1;
    delivered = platformState;
    return 1;
  }
#endif
#ifdef SPINON_LINKS
  // 표면이 없으면 다음 배치에서 가장 최근에 받은 경로 하나만 전달한다.
  std::string pendingRoute;
  bool initialRoute = false;

  static std::string internalPath(const std::string &url) {
    const std::string prefix = std::string(kLinkScheme) + "://app";
    if (url.size() <= prefix.size() || url.size() > 2048 ||
        !url.starts_with(prefix) || url[prefix.size()] != '/') return {};
    for (unsigned char c : url) if (c < 0x21 || c > 0x7e) return {};
    return url.substr(prefix.size());
  }

  bool applyRoute() {
    if (pendingRoute.empty()) return true;
    // 바깥 주소에서 온 바이트는 모두 고정 길이 이스케이프로만 넣는다.
    const char *digits = "0123456789abcdef";
    std::string call = "globalThis[Symbol.for('spinon.router.receive')]?.('";
    for (unsigned char c : pendingRoute) {
      call += "\\x";
      call += digits[c >> 4];
      call += digits[c & 15];
    }
    call += initialRoute ? "',true)" : "',false)";
    pendingRoute.clear();
    return !spinon_runtime_gpu_host_eval(host, call.c_str(), timeout, report, sizeof(report));
  }
#endif
  // 0은 문서 갱신, 양수는 해당 세대의 프레임 한 번을 예약한다.
  using Wake = std::function<void(uint64_t)>;
  Wake notify;
  uint64_t frameEpoch = 0, lastStamp = 0;

  bool watch(Wake schedule) {
    if (notify) return false;
    notify = std::move(schedule);
#ifdef SPINON_OTA_PREVIEW
    // 첫 surface가 정해져야 후보를 평가하고 콜백을 등록할 수 있다.
    return true;
#else
    return host && bindWatch();
#endif
  }

  bool bindWatch() {
    // host_free가 JS 스레드의 종료를 기다린 뒤 멤버를 파괴한다.
    return !spinon_runtime_gpu_host_watch_document(host, [](void *data) {
      (*static_cast<Wake *>(data))(0);
    }, &notify) && !spinon_runtime_gpu_host_watch_frames(host, [](void *data, uint64_t epoch) {
      (*static_cast<Wake *>(data))(epoch);
    }, &notify);
  }

  void setFrameEpoch(uint64_t epoch) {
    if (!host || frameEpoch == epoch) return;
    if (!spinon_runtime_gpu_host_frame_epoch(host, epoch)) {
      frameEpoch = epoch;
      lastStamp = 0;
    }
  }

  void pulse(uint64_t epoch, uint64_t stamp, uint64_t ageUs) {
    if (!epoch || epoch != frameEpoch) return;
    // OS 시각 중복이나 순간적인 잠금 경합이면 새 신호를 기다린다.
    if (stamp <= lastStamp) return notify(epoch);
    int result = spinon_runtime_gpu_host_submit_frame(host, epoch, stamp, ageUs);
    if (result == -5) notify(epoch);
    if (!result) lastStamp = stamp;
  }

  void pauseTimers(bool paused) {
#ifdef SPINON_OTA_PREVIEW
    waitingPaused = paused;
#endif
    if (host) spinon_runtime_gpu_host_pause_timers(host, paused);
  }

  int refreshDocument() {
    if (!mounted) return 0;
    int state = spinon_runtime_gpu_host_refresh_document(host, timeout, report, sizeof(report));
    if (state == 0) return 0;
    return state == 1 && draw() ? 1 : -1;
  }
#ifdef SPINON_CLI_PREVIEW
  std::string source;
#ifdef SPINON_EMBEDDED_GRAPH
  std::string graphTarget = kGraphTarget;
#endif
  bool submitted = false;
  long long submitUs = 0;
  bool failed = false;
  const char *script() const { return source.c_str(); }
#else
  const char *script() const { return kRenderer; }
#endif

  SpinonRuntimeGpuHost *createSession(const char *html, size_t length, const char *directory) {
    auto *data = reinterpret_cast<const uint8_t *>(html);
#ifdef SPINON_SETTINGS_HOST
#ifdef SPINON_NETWORK_HOST
    const char *origin = kNetworkOrigin;
#else
    const char *origin = nullptr;
#endif
    return spinon_runtime_gpu_host_new_settings_app(data, length, directory, kStorageId, origin,
        report, sizeof(report));
#elif defined(SPINON_NETWORK_HOST)
    return spinon_runtime_gpu_host_new_network_app(data, length,
        reinterpret_cast<const uint8_t *>(kNetworkOrigin), sizeof(kNetworkOrigin) - 1,
        report, sizeof(report));
#else
    return spinon_runtime_gpu_host_new_app(data, length, report, sizeof(report));
#endif
  }

  explicit AppHost(const char *dir, const char *settings = nullptr) {
#if defined(__APPLE__) && TARGET_OS_IOS && defined(__OBJC__)
    spinon_runtime_gpu_install_emoji_painter(spinon_emoji::draw);
#endif
#ifdef SPINON_CLI_PREVIEW
    std::string shell = kShell;
    source = kRenderer;
#ifdef SPINON_EMBEDDED_GRAPH
    if (!dir || !spinon_preview::ReadDocument(dir, shell, source, &graphTarget)) return;
#else
    if (!dir || !spinon_preview::ReadDocument(dir, shell, source)) return;
    source.insert(0, spinon_preview::kStart);
#endif
    host = createSession(shell.data(), shell.size(), settings ? settings : dir);
#elif defined(SPINON_OTA_PREVIEW)
    otaDirectory = settings ? settings : dir;
#else
    host = createSession(kShell, sizeof(kShell) - 1, settings ? settings : dir);
#endif
  }

#ifdef SPINON_OTA_PREVIEW
  std::string otaDirectory;
  bool waitingPaused = false, started = false;
  bool startOta(int width, int height, float scale, bool dark) {
    if (started) return host && mounted;
    if (!notify) return false;
    started = true;
    host = spinon_runtime_gpu_host_new_ota_preview(
        reinterpret_cast<const uint8_t *>(kShell), sizeof(kShell) - 1, otaDirectory.c_str(),
        reinterpret_cast<const uint8_t *>(kGraphTarget), sizeof(kGraphTarget) - 1,
        reinterpret_cast<const uint8_t *>(kRenderer), sizeof(kRenderer) - 1,
        reinterpret_cast<const uint8_t *>(kOtaPolicy), sizeof(kOtaPolicy) - 1, width, height, scale, dark,
        report, sizeof(report));
    mounted = host != nullptr;
    if (mounted) mounted = bindWatch();
    if (mounted) pauseTimers(waitingPaused);
    return mounted;
  }
#endif

  void status(bool ok) {
#ifdef SPINON_CLI_PREVIEW
    if ((!ok && !failed) || (ok && mounted && !submitted && !failed)) {
      spinon_preview::DocumentStatus(ok);
      if (ok) submitted = true;
      else failed = true;
    }
#endif
  }
  AppHost(const AppHost &) = delete;
  AppHost &operator=(const AppHost &) = delete;
  ~AppHost() {
    if (host) spinon_runtime_gpu_host_free(host);
  }

  bool layout(int width, int height, float scale, bool dark) {
    gesture.stop();
    // 루트 HTML 경로가 기기 배율과 viewport 메타를 적용하므로 입력은 물리 픽셀이다.
    if (!host || spinon_runtime_gpu_host_set_environment(host, width, height,
                                                         scale, dark, timeout, report, sizeof(report))) return false;
#ifdef SPINON_PLATFORM_EVENTS
    if (platformState.empty() || sendPlatform() < 0) return false;
#endif
    if (!mounted) {
#ifdef SPINON_EMBEDDED_GRAPH
      if (spinon_runtime_gpu_host_eval_embedded(host,
#ifdef SPINON_CLI_PREVIEW
          reinterpret_cast<const uint8_t *>(graphTarget.data()), graphTarget.size(),
          reinterpret_cast<const uint8_t *>(source.data()), source.size(),
#else
          reinterpret_cast<const uint8_t *>(kGraphTarget), sizeof(kGraphTarget) - 1,
          reinterpret_cast<const uint8_t *>(kRenderer), sizeof(kRenderer) - 1,
#endif
          timeout, report, sizeof(report))) return false;
#else
      if (spinon_runtime_gpu_host_eval(host, script(), timeout, report, sizeof(report))) return false;
#endif
      mounted = true;
    }
#ifdef SPINON_LINKS
    if (!applyRoute()) return false;
#endif
    return draw();
  }

  // OS에는 앱에서 받은 주소 대신 빌드 때 고정한 문자열만 전달한다.
  // nullptr는 기존 클릭 처리, 빈 문자열은 거절을 뜻한다.
  int actionAt(float x, float y) {
#if defined(SPINON_CAMERA) || defined(SPINON_HAPTIC) || defined(SPINON_FILE_PICKER)
#ifdef SPINON_CLI_PREVIEW
    if (kPick) return 0;
#endif
    if (!mounted) return 0;
    int kind = spinon_runtime_gpu_host_platform_action_at(host, x, y);
#ifdef SPINON_FILE_PICKER
    if (kind == 3) return kind;
#endif
#ifdef SPINON_HAPTIC
    if (kind == 1) return kind;
#endif
#ifdef SPINON_CAMERA
    if (kind == 2) return kind;
#endif
#endif
    return 0;
  }

  bool replyFile(int code, const std::string &name, const std::string &data) {
    // OS에서 받은 이름은 JS 문자열에 직접 넣지 않는다. 두 값 모두 표준 Base64만 허용한다.
    constexpr const char *alphabet = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789+/=";
    if (!mounted || code < 1 || code > 4 || name.size() > 1368 || data.size() > 349528 ||
        name.find_first_not_of(alphabet) != std::string::npos ||
        data.find_first_not_of(alphabet) != std::string::npos) return false;
    std::string script = "globalThis[Symbol.for('spinon.platform.file')]?.(" +
        std::to_string(code) + ",'" + name + "','" + data + "')";
    return !spinon_runtime_gpu_host_eval(host, script.c_str(), timeout, report, sizeof(report)) && draw();
  }

  bool replyAction(int kind, int status) {
    if (!mounted || !((kind == 1 && status >= 1 && status <= 2) ||
                      (kind == 2 && status >= 2 && status <= 5))) return false;
    std::string script = "globalThis[Symbol.for('spinon.platform.action')]?.(" +
        std::to_string(kind) + "," + std::to_string(status) + ")";
    return !spinon_runtime_gpu_host_eval(host, script.c_str(), timeout, report, sizeof(report)) && draw();
  }

  const char *external(float x, float y) {
#ifdef SPINON_EXTERNAL_LINKS
#ifdef SPINON_CLI_PREVIEW
    if (kPick) return nullptr;
#endif
    if (!mounted) return nullptr;
    char *href = spinon_runtime_gpu_host_link_at(host, x, y);
    if (!href) return nullptr;
    std::string selected(href);
    spinon_runtime_gpu_controls_free(href);
    for (const char *url : kExternalLinks) {
      if (selected == url) return url;
    }
    return "";
#else
    return nullptr;
#endif
  }

  bool tap(float x, float y, uint64_t from, uint64_t to, bool touch) {
#ifdef SPINON_CLI_PREVIEW
    if (kPick && mounted) {
      char *tree = spinon_runtime_gpu_host_inspect_at(host, x, y);
      spinon_preview::DocumentTree(tree, submitUs);
      spinon_runtime_gpu_controls_free(tree);
      return true;
    }
#endif
    if (!mounted) return false;
    if (!touch) {
      const int status = spinon_runtime_gpu_host_activate(host, x, y, timeout, report, sizeof(report));
      return status == -13 ? refreshDocument() == 1 : !status && draw();
    }
#ifdef SPINON_CLI_FRAME_PROBE
    spinon_preview::TapFrames::Input input{{}, from, to};
    auto send = [&] {
      input.choice = spinon_runtime_gpu_host_tap_with_selection(host, x, y, timeout, report, sizeof(report));
      return input.choice.status;
    };
    auto submit = [&] { return draw(false, &input); };
#else
    auto send = [&] { return spinon_runtime_gpu_host_tap(host, x, y, timeout, report, sizeof(report)); };
    auto submit = [&] { return draw(); };
#endif
    int status = send();
    if (status != -13) return !status && submit();
    // V8이 JS 호출 전에 대상 불일치를 확정한 경우만 새로 그린다.
    // 접근성 동작과 바뀐 버튼은 다시 활성화하지 않는다.
    if (refreshDocument() != 1) return false;
    if (!sameButton(from, to, x, y)) return true;
    status = send();
    return status == -13 ? refreshDocument() == 1 : !status && submit();
  }

  bool sameButton(uint64_t from, uint64_t to, float x, float y) {
#ifdef SPINON_CLI_PREVIEW
    if (kPick) return false;
#endif
    if (!mounted) return false;
#ifdef SPINON_CLI_FRAME_PROBE
    const int match = spinon_runtime_gpu_host_check_button(host, from, to, x, y);
    if (match != 1) frames.rejected(from, to, match);
#else
    const int match = spinon_runtime_gpu_host_same_button(host, from, to, x, y);
#endif
    return match == 1;
  }

  std::string controls(uint64_t revision) {
    char *json = spinon_runtime_gpu_host_touch_controls(host, revision);
    // 표시 직후 문서가 바뀌면 이전 장면에서는 컨트롤을 읽을 수 없다.
    // 정상 빈 배열은 그대로 전달한다. 새 문서를 표시한 경우에만 한 번 더 읽는다.
    if (!json && refreshDocument() == 1) json = spinon_runtime_gpu_host_touch_controls(host, revision);
    if (!json) return {};
    std::string result(json);
    spinon_runtime_gpu_controls_free(json);
    return result;
  }

  bool edit(uint64_t node, const uint16_t *value, size_t length, int anchor, int caret, bool composing) {
    static constexpr uint16_t empty = 0;
    if (!mounted) return false;
    const auto text = length ? value : &empty;
    // 일부 입력기는 편집 도중 선택을 잠시 지운다. 이때 위치를 꾸며 내지 않는다.
    if (anchor < 0 || caret < 0 || size_t(anchor) > length || size_t(caret) > length)
      anchor = caret = -1;
    return !spinon_runtime_gpu_host_editor_input(host, node, text, length, anchor, caret,
                                                  composing, timeout, report, sizeof(report)) && draw();
  }

  void observeSelection(uint64_t sequence, uint64_t node, const uint16_t *value,
                        size_t length, int anchor, int caret, uint32_t flags) {
    if (!mounted || anchor < 0 || caret < 0) return;
    static constexpr uint16_t empty = 0;
    // 새 장면이 이미 표시되었다면 이전 위치를 버린다. 재시도나 그리기가 필요하지 않다.
    spinon_runtime_gpu_host_observe_editor_selection(host, sequence, node, length ? value : &empty,
                                                     length, anchor, caret, flags);
  }

  SpinonScroll scroll{};
  spinon_scroll::Gesture gesture;
  bool drag(float x, float y, int dx, int dy, bool start) {
    if (!mounted) return false;
    using Step = spinon_scroll::Gesture::Step;
    const auto action = gesture.advance(start, x, y, dx, dy);
    if (action == Step::Ignore) return true;
    if (action == Step::Pick &&
        spinon_runtime_gpu_host_scroll_target_at(host, gesture.x(), gesture.y(), dx, dy, &scroll)) {
      gesture.stop();
      return false;
    }
    const auto target = scroll.target;
    if (spinon_runtime_gpu_host_scroll_by(host, target, dx, dy, &scroll)) {
      gesture.stop();
      return false;
    }
    // 대상이 사라지면 FFI는 움직이지 않고 문서의 위치를 돌려준다.
    // 번호 0은 문서 자체이므로 다음 이동이나 관성에서 새 대상으로 쓰면 안 된다.
    if (scroll.target != target) gesture.stop();
    const bool ok = draw(true);
    if (!ok) gesture.stop();
    return ok;
  }

  // 한 번에 한 프레임을 요청한다. -1은 실패, 0은 정지, 1은 다음 프레임이다.
  int coast(double velocity, double from, double to) {
    if (!gesture.active()) return 0;
    const auto step = spinon_scroll::momentum(velocity, from, to);
    if (!step.dy) return step.more ? 1 : 0;
    const auto previous = scroll;
    if (!drag(0, 0, 0, step.dy, false)) return -1;
    if (!step.more || previous.target != scroll.target || previous.y == scroll.y) return 0;
    return step.dy > 0 ? scroll.y < scroll.end_y : scroll.y > scroll.start_y;
  }

#ifdef SPINON_CLI_PREVIEW
  int updateStyle() {
#ifdef SPINON_EMBEDDED_GRAPH
    // 청크 미리보기는 프로세스 재시작 시 하나의 그래프만 받는다.
    return 0;
#else
    if (!mounted || failed) return 0;
    std::string body;
    uint32_t ticket = 0;
    const bool js = spinon_preview::TakeUpdate(true, ticket, body);
    if (!js && !spinon_preview::TakeUpdate(false, ticket, body)) return 0;
    if (js) body.insert(0, spinon_preview::kStart);
    const bool applied = js
        ? !spinon_runtime_gpu_host_eval(host, body.c_str(), timeout, report, sizeof(report))
        : !spinon_runtime_gpu_host_replace_style(host, reinterpret_cast<const uint8_t *>(body.data()),
                                                 body.size(), timeout, report, sizeof(report));
    const bool ok = applied && draw();
    spinon_preview::UpdateResult(js, ticket, ok);
    return ok ? 1 : -1;
#endif
  }
#endif

#ifdef SPINON_CLI_FRAME_PROBE
  bool draw(bool fromScroll = false, const spinon_preview::TapFrames::Input *input = nullptr) {
#else
  bool draw(bool fromScroll = false) {
#endif
#ifdef SPINON_CLI_PREVIEW
    const auto start = std::chrono::steady_clock::now();
#endif
    SpinonSurfaceFrame frame{};
    bool ok = !spinon_runtime_gpu_host_sync_viewport(host, timeout, report, sizeof(report));
    if (ok) {
      const int result = fromScroll
          ? spinon_runtime_gpu_host_reserve_scroll_frame(host, &frame)
          : spinon_runtime_gpu_host_reserve_surface_frame(host, &frame);
      // 제출을 유지하면 새 프레임 번호, 검사 결과, OTA 표시 신호를 만들지 않는다.
      if (fromScroll && result == 1) return true;
      if (result) std::snprintf(report, sizeof(report), "화면 제출 예약 실패 %d", result);
      ok = !result && !spinon_runtime_gpu_host_draw_reserved(host, frame, report, sizeof(report));
    }
#ifdef SPINON_OTA_PREVIEW
    if (ok && spinon_runtime_gpu_host_ota_presented(host)) return false;
#endif
#ifdef SPINON_CLI_PREVIEW
    const auto elapsed = std::chrono::steady_clock::now() - start;
    char *tree = ok ? spinon_runtime_gpu_host_inspect(host) : nullptr;
    submitUs = std::chrono::duration_cast<std::chrono::microseconds>(elapsed).count();
    spinon_preview::DocumentTree(tree, submitUs);
    spinon_runtime_gpu_controls_free(tree);
#ifdef SPINON_CLI_FRAME_PROBE
    if (ok) frames.submitted(frame, input);
#endif
#endif
    return ok;
  }
};
