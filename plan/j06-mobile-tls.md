# J06 · 모바일 HTTPS 전송

2026-12-28 · 0.1.0-draft · [네트워크 설정](../spec/api/network.md) · [요청 제한](../spec/internal/0123-network-host.md)

- 로컬 평문 확인과 별도로 문서 앱의 기본 TLS 클라이언트를 사용한다. 정상 전송은 의존성을 받은 공개 npm 레지스트리에 GET으로 react 19.2.8의 공개 메타데이터를 읽는다. 전송하는 인증 정보와 요청 본문, 프로젝트 자료가 없고 내려받은 코드를 실행하지 않는다. HTTP 200, 수신 JSON의 name·version·dist.integrity를 저장소 bun.lock의 고정값과 비교한다.
- 별도의 앱에서 일회성 자체 서명 인증서와 127.0.0.1을 사용하는 로컬 HTTPS 서버에 요청한다. 인증서를 신뢰 목록에 설치하거나 검증을 끄지 않는다. Android에서는 해당 포트만 adb reverse로 연결한다. 모바일에서 TLS 연결 시도를 서버가 관찰하고, HTTP 요청이 도달하지 않으며 JS에는 TypeError가 전달되어야 한다. 서버에 연결되지 않은 경우에는 인증서 거절로 판정하지 않는다.
- Node 24.20.0과 React 19.2.8, Vite 8.3.1과 Rspack 2.2.7, Chrome 159와 Android 37.1 ARM64 AVD, iOS 26.2 Simulator를 사용한다. 첫 표시에서 OS 트리의 버튼을 누르고 최종 화면과 결과 순서를 기록한다. Chrome의 로컬 접근 정책은 모바일과 별도 기록한다. 외부 서버 장애와 앱 오류를 구분한다. 실기기, 사용자 신뢰 저장소, 전체 TLS 및 Fetch 규격은 판정하지 않는다.
