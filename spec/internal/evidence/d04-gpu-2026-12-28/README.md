# D04·X01 · 서명 문서의 시작·입력과 오프라인 복구

2026-12-28 · 0.1.0-draft · [사전 계획](../../../../plan/x01-ota-gpu.md) · [인터페이스](../../0133-ota-gpu.md) · [실행기](../../../../packages/cli/scripts/check-ota-app.mjs)

## 재현

Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7을 사용한다. Android 37.1 ARM64 전용 AVD와 iPhone 17 Pro iOS 26.2 ARM64 시뮬레이터를 켜고 SPINON_SIM_DEVICE_SET과 전용 idb 소켓을 지정한다. 도구는 매 조합에 임시 Ed25519 키 한 쌍을 메모리에서 만들고 A의 바이너리를 한 번만 설치한다. 각 앱에서 새 그래프 ID, 공개키와 설정 범위가 달라진다. B부터 F까지는 App.jsx와 지연 모듈, 여백을 바꿔 후보를 만들고 로컬 서명과 pack-local을 거친다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-ota-app.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler"
done
cargo test --locked --release -p spinon-ota --features local-publisher
cargo test --locked --lib -p spinon-ffi --features cli-document-preview,ota-preview
node --test packages/cli/test/ota-preview.test.mjs
```

[Android Vite](vite/android.json) · [iOS Vite](vite/ios.json) · [Android Rspack](rspack/android.json) · [iOS Rspack](rspack/ios.json)

각 결과에 대상, 앱 ID, 매니페스트 해시, 전송 크기, 21단계별 OS 트리·화면 해시와 상태의 필요한 필드를 담았다. 각 폴더에 signed-tap, pending, recover-tap, corrupt-tap 화면을 보관했다. 나머지 캡처는 재현 명령의 출력 경로에서 확인한다. 상태 손상 뒤에는 이전 파일이 그대로 invalid인지 확인하고 상태 요약은 null로 둔다.

|실행|화면과 상태|순번|
|---|---|---|
|내장 A|버튼 위치 28 CSS px. 탭 뒤 A+|0|
|B 설치·재시작|44 CSS px. 처음만 trial, 두 번 모두 탭 전 starting, B+ 뒤 둘 다 해제|1|
|C 서명 변조·B 재생|B 유지, 보고 추가 없음|1|
|C 평가 예외|javascript 보고와 B 복구|4|
|D 반환 없는 JS|timeout 보고와 B 복구|6|
|E 실행 중 강제 종료|첫 화면 E에서 두 플래그 유지, 탭 없이 종료|7|
|다음 시작|interrupted 보고와 B 복구, B+ 재확인|8|
|후속 F|36 CSS px. F+ 뒤 확정|9|
|상태 파일 손상|파일을 덮어쓰지 않고 내장 A, 탭 뒤 A+|기존 값 신뢰 안 함|

세 실패 모두 후보와 복구 ID, 원인, 순번, 증가하는 실행 번호를 비교한다. 탭 뒤 같은 지연 모듈의 두 요청이 같은 객체이고 평가 횟수가 1일 때만 +가 표시된다. 버튼 x의 허용 오차는 1 CSS px다. Android는 물리 좌표 74, 116, 95를 2.625로 나눈다. iOS는 포인트 단위로 읽는다.

## 수정 중 발견한 문제

- 처음 만든 C는 무조건 throw 뒤의 지연 import를 Vite가 제거해 연결되지 않은 출력으로 거절됐다. 런타임 전역 값의 초기 상태를 확인한 뒤 C·D의 실패를 일으켜 청크 관계를 보존했다.
- 처음 설치한 Android A는 화면 트리 수집에 실패했다. 같은 APK를 다시 설치했을 때 시작 상태 파일과 BuiltinFailed가 남았다. 기존 호스트가 첫 배율을 설정하기 전에 문서 평가와 첫 장면 생성을 요청했다. 배율 없는 root HTML 장면은 거절된다. 두 플랫폼에서 첫 표면 크기를 받은 뒤 환경을 먼저 적용하도록 수정했다. 표면 없는 화면을 성공으로 세지 않았다.
- 자체 호스트가 보고하는 GPU 제출과 별도로 OS 화면과 입력을 확인했다. OS가 물리 화면에 표시한 시각, 실기기 종료 신호, 운영 서버 보고, 운영 키와 사용자 자료 이행은 측정하지 않았다.
