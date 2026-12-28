#pragma once
#if !defined(SPINON_CLI_PREVIEW) || !defined(SPINON_ENABLE_C04_RUNTIME_GPU) || defined(SPINON_EMBEDDED_GRAPH)
#error "Inspector는 단일 문서의 개발 앱에서만 사용합니다"
#endif
#include <v8-inspector.h>
#include <cerrno>
#include <fcntl.h>
#include <poll.h>
#include <sys/socket.h>
#include <sys/un.h>

namespace spinon_preview {
class Inspector final : public v8_inspector::V8InspectorClient,
                        public v8_inspector::V8Inspector::Channel {
  using View = v8_inspector::StringView;
  using Message = std::unique_ptr<v8_inspector::StringBuffer>;
  using Engine = v8_inspector::V8Inspector;
  using Clock = std::chrono::steady_clock;
  static constexpr size_t kRequest = 1024 * 1024;
  static constexpr size_t kResponse = 32 * 1024 * 1024;

  v8::Isolate *isolate_;
  v8::Global<v8::Context> context_;
  std::unique_ptr<Engine> engine_;
  std::shared_ptr<v8_inspector::V8InspectorSession> session_;
  std::string path_, input_, output_;
  int server_ = -1, peer_ = -1;
  bool paused_ = false, failed_ = false;
  Clock::time_point next_{};

  static bool Configure(int fd) {
    if (fd < 0 || fcntl(fd, F_SETFD, FD_CLOEXEC) < 0 ||
        fcntl(fd, F_SETFL, O_NONBLOCK) < 0) return false;
#ifdef __APPLE__
    // Darwin 기본 송신 버퍼가 작으면 인라인 맵의 나머지를 매 틱마다 조금씩만 보낸다.
    int bytes = 256 * 1024;
    setsockopt(fd, SOL_SOCKET, SO_SNDBUF, &bytes, sizeof(bytes));
    int yes = 1;
    if (setsockopt(fd, SOL_SOCKET, SO_NOSIGPIPE, &yes, sizeof(yes))) return false;
#endif
    return true;
  }

  static View Bytes(std::string_view s) {
    return View(reinterpret_cast<const uint8_t *>(s.data()), s.size());
  }

  void Flush() {
    size_t offset = 0;
    while (!failed_ && offset < output_.size()) {
      auto n = send(peer_, output_.data() + offset, output_.size() - offset,
#ifdef __APPLE__
                    0
#else
                    MSG_NOSIGNAL
#endif
      );
      if (n > 0) offset += static_cast<size_t>(n);
      else if (n < 0 && errno == EINTR) continue;
      else {
        failed_ = !n || errno != EAGAIN;
        break;
      }
    }
    output_.erase(0, offset);
  }

  void Send(Message msg) {
    if (failed_ || peer_ < 0) return;
    auto view = msg->string();
    if (view.length() > kResponse) { failed_ = true; return; }
    if (view.is8Bit()) {
      output_.append(reinterpret_cast<const char *>(view.characters8()), view.length());
    } else {
      v8::HandleScope scope(isolate_);
      v8::Local<v8::String> value;
      if (!v8::String::NewFromTwoByte(isolate_, view.characters16(),
            v8::NewStringType::kNormal, static_cast<int>(view.length())).ToLocal(&value)) {
        failed_ = true;
        return;
      }
      v8::String::Utf8Value text(isolate_, value);
      if (!*text) { failed_ = true; return; }
      output_.append(*text, text.length());
    }
    output_.push_back('\n');
    if (output_.size() > kResponse) failed_ = true;
    Flush();
  }

  void Drain() {
    Flush();
    // 재진입할 수 있으므로 명령은 호출 전에 수신 버퍼에서 뺀다.
    for (int step = 0; step < 64 && !failed_; ++step) {
      size_t end = input_.find('\n');
      if (end == std::string::npos) {
        if (input_.size() > kRequest) { failed_ = true; return; }
        char bytes[16384];
        auto n = recv(peer_, bytes, sizeof(bytes), 0);
        if (n <= 0) {
          failed_ = !n || (errno != EAGAIN && errno != EINTR);
          return;
        }
        input_.append(bytes, n);
        continue;
      }
      if (!end || end > kRequest) { failed_ = true; return; }
      std::string command(input_, 0, end);
      input_.erase(0, end + 1);
      v8::HandleScope scope(isolate_);
      session_->dispatchProtocolMessage(Bytes(command));
    }
  }

  void Disconnect() {
    failed_ = true;
    session_.reset();
    if (peer_ >= 0) close(peer_);
    peer_ = -1;
    output_.clear();
    input_.clear();
  }

 public:
  Inspector(v8::Isolate *isolate, v8::Local<v8::Context> context)
      : isolate_(isolate), context_(isolate, context) {
#ifdef __APPLE__
    // Simulator의 Documents 절대 경로는 sockaddr_un에 들어가지 않는다.
    char name[104]{};
    auto *file = std::fopen((TracePath() + ".socket").c_str(), "rb");
    if (!file) return;
    size_t count = std::fread(name, 1, sizeof(name), file);
    std::fclose(file);
    if (count == sizeof(name) || !std::string_view(name).starts_with("/tmp/spinon-")) return;
    std::string path(name);
#else
    std::string path = TracePath() + ".cdp";
#endif
    sockaddr_un address{};
    if (path.size() >= sizeof(address.sun_path)) return;
    address.sun_family = AF_UNIX;
    std::memcpy(address.sun_path, path.c_str(), path.size() + 1);
    server_ = socket(AF_UNIX, SOCK_STREAM, 0);
    if (!Configure(server_) || bind(server_, reinterpret_cast<sockaddr *>(&address), sizeof(address))) return;
    path_ = path;
    if (listen(server_, 1)) return;
    engine_ = Engine::create(isolate, this);
    engine_->contextCreated(v8_inspector::V8ContextInfo(context, 1, Bytes("Spinon")));
    next_ = Clock::now();
  }

  ~Inspector() override {
    Disconnect();
    if (engine_) engine_->contextDestroyed(context_.Get(isolate_));
    engine_.reset();
    if (server_ >= 0) close(server_);
    if (!path_.empty()) unlink(path_.c_str());
  }

  int64_t Delay() const {
    if (!engine_) return INT64_MAX;
    return std::chrono::ceil<std::chrono::microseconds>(next_ - Clock::now()).count();
  }

  void Poll() {
    if (peer_ < 0) {
      peer_ = accept(server_, nullptr, nullptr);
      if (peer_ >= 0) {
        failed_ = !Configure(peer_);
        if (!failed_) session_ = engine_->connectShared(
            1, this, {}, Engine::kFullyTrusted, Engine::kNotWaitingForDebugger);
        if (!session_) failed_ = true;
      }
    }
    if (peer_ >= 0) {
      Drain();
      if (failed_) Disconnect();
    }
    next_ = Clock::now() + std::chrono::milliseconds(
        peer_ < 0 ? 100 : (output_.empty() ? 16 : 2));
  }

  v8::Local<v8::Context> ensureDefaultContextInGroup(int group) override {
    return group == 1 ? context_.Get(isolate_) : v8::Local<v8::Context>();
  }
  void sendResponse(int, Message msg) override { Send(std::move(msg)); }
  void sendNotification(Message msg) override { Send(std::move(msg)); }
  void flushProtocolNotifications() override { Flush(); }
  void quitMessageLoopOnPause() override { paused_ = false; }
  void runMessageLoopOnPause(int) override {
    paused_ = true;
    const auto limit = Clock::now() + std::chrono::seconds(60);
    while (paused_ && !failed_ && Clock::now() < limit && !isolate_->IsExecutionTerminating()) {
      Drain();
      if (!paused_ || failed_) break;
      pollfd wait{peer_, static_cast<short>(POLLIN | (output_.empty() ? 0 : POLLOUT)), 0};
      if (poll(&wait, 1, 30) < 0 && errno != EINTR) failed_ = true;
    }
    // 콜백이 끝날 때까지 세션을 소유한다. 정리는 바깥 작업에서만 한다.
    if (paused_) session_->resume();
    paused_ = false;
  }
};
}  // namespace spinon_preview
