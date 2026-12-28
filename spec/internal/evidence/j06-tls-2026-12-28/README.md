# J06 · 공개 HTTPS 응답과 자체 서명 인증서 거절

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/j06-mobile-tls.md) · [전송 계약](../../../api/network.md) · [앱](../../../../packages/cli/scripts/tls-input.jsx) · [검사기](../../../../packages/cli/scripts/check-tls.mjs)

Node 24.20.0과 OpenSSL 4.1.1, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7을 사용했다. Chrome 159, Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 앱마다 대기와 결과 두 화면을 대조했다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-tls.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler"
done
```

- registry는 의존성 잠금 파일에 있는 react 19.2.8의 공개 메타데이터를 익명 GET으로 읽는다. 상태 200, name, version과 dist.integrity가 모두 일치해야 화면에 일치를 표시한다. 리다이렉트와 자격 증명을 사용하지 않는다. 내려받은 패키지를 설치하거나 실행하지 않는다.
- local은 별도의 프로젝트에 127.0.0.1의 임시 HTTPS 포트 한 개만 설정한다. 인증서는 이 주소의 IP SAN을 가진 하루 기한 자체 서명 인증서다. 키와 인증서 파일은 읽은 즉시 지운다. 신뢰 목록을 바꾸지 않는다. Android는 시험 포트의 역방향 연결만 추가하고 끝나면 제거한다.
- 실행별 JSON은 기기 정보와 앱 파일 해시, 읽은 화면 트리와 같은 이름의 PNG 해시를 포함한다. 로컬 시험에서는 서버가 받은 연결 수와 TLS 오류, 핸드셰이크 완료 수, HTTP 요청 수를 덧붙인다.

|환경|응답 확인|자체 서명 거절|
|---|---|---|
|Chrome|[Vite](vite/web-registry-result.json) · [Rspack](rspack/web-registry-result.json)|[Vite](vite/web-local-result.json) · [Rspack](rspack/web-local-result.json)|
|Android|[Vite](vite/android-registry-result.json) · [Rspack](rspack/android-registry-result.json)|[Vite](vite/android-local-result.json) · [Rspack](rspack/android-local-result.json)|
|iOS|[Vite](vite/ios-registry-result.json) · [Rspack](rspack/ios-registry-result.json)|[Vite](vite/ios-local-result.json) · [Rspack](rspack/ios-local-result.json)|

정상 서버에 대한 여섯 응답은 잠금 파일과 일치했다. 자체 서명 서버에 대한 여섯 요청은 모두 JS에서 TypeError였다. 서버는 각 실행에서 CERTIFICATE_UNKNOWN 경보를 받았고 핸드셰이크 완료와 HTTP 요청은 0건이었다. 네트워크 단절이나 DNS 실패만으로 이 판정을 내리지 않는다.

외부 레지스트리와 인터넷 연결이 필요한 검사다. 마지막 인자를 registry 또는 local로 지정하면 해당 경로만 실행한다. 하나의 공개 서버와 일회성 로컬 인증서를 대조했으며 사용자 인증서를 추가한 기기, 실기기와 모든 TLS 설정에 대한 판정은 남아 있다.
