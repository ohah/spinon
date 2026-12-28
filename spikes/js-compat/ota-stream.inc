// 전용 루프백 서버의 길이가 고정된 응답만 읽는다. 제품 HTTP 클라이언트가 아니다.
struct OtaStream {
  int fd;
  size_t remaining;
};

int32_t ReadOta(void *user, uint8_t *data, size_t capacity) {
  auto &stream = *static_cast<OtaStream *>(user);
  if (!stream.remaining) return 0;
  size_t count = capacity < stream.remaining ? capacity : stream.remaining;
  const auto n = recv(stream.fd, data, count < 317 ? count : 317, 0);
  if (n <= 0) return -1;
  stream.remaining -= n;
  return static_cast<int32_t>(n);
}

int DownloadOta(SpinonOta *ota, const std::string &id, int port) {
  const int fd = socket(AF_INET, SOCK_STREAM, 0);
  Check(fd >= 0, "전송 소켓");
  sockaddr_in addr{};
  addr.sin_family = AF_INET;
  addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
  addr.sin_port = htons(port);
  timeval timeout{3, 0};
  Check(setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof(timeout)) == 0 &&
        setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &timeout, sizeof(timeout)) == 0, "소켓 대기 제한");
  Check(connect(fd, reinterpret_cast<sockaddr *>(&addr), sizeof(addr)) == 0, "전송 연결");
  const auto request = "GET /bundle/" + id + " HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
  Check(send(fd, request.data(), request.size(), 0) == static_cast<ssize_t>(request.size()), "전송 요청");
  std::string header;
  while (!header.ends_with("\r\n\r\n")) {
    char ch;
    Check(header.size() < 2048 && recv(fd, &ch, 1, 0) == 1, "전송 헤더");
    header.push_back(ch);
  }
  const std::string field = "\r\nContent-Length: ";
  const auto start = header.find(field);
  Check(header.starts_with("HTTP/1.1 200 ") && start != std::string::npos, "전송 응답");
  const auto length = std::stoull(header.substr(start + field.size()));
  Check(length && length <= 264ULL*1024*1024, "전송 길이");
  OtaStream stream{fd, static_cast<size_t>(length)};
  const int result = spinon_ota_install_stream(ota, ReadOta, &stream, 10000);
  close(fd);
  Check(result != 0 || !stream.remaining, "전체 수신");
  std::printf("stream=%s bytes=%llu read=%llu status=%d\n", id.c_str(), length, length-stream.remaining, result);
  return result;
}
