# D04 · 서명 앱의 한도 초과와 같은 업데이트의 재시도

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/d04-preview-limit.md) · [앱 시작 규칙](../../0133-ota-gpu.md#앱별-파일-한도) · [실행 결과](check.log)

macOS ARM64에서 Rust 1.100.0, Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7을 사용했다. Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에 개발 서명 앱을 각각 설치했다. 앱별 파일 상한은 131072바이트로 설정했다.

| 앱 | 원본 방식의 묶음 바이트 | 압축 사용 묶음 바이트 | 결과 |
| --- | ---: | ---: | --- |
| [Vite Android](vite/android/result.json) | 377010 | 103558 | A 유지 후 B 설치 |
| [Vite iOS](vite/ios/result.json) | 377002 | 103550 | A 유지 후 B 설치 |
| [Rspack Android](rspack/android/result.json) | 459213 | 118885 | A 유지 후 B 설치 |
| [Rspack iOS](rspack/ios/result.json) | 459205 | 118877 | A 유지 후 B 설치 |

[수집기](../../../../packages/cli/scripts/check-ota-app.mjs)는 같은 서명, 릴리스 본문, 매니페스트와 객체를 사용한다. [대조군](../../../../packages/cli/scripts/ota-size-control.mjs)은 압축 사용 묶음에서 gzip 본문만 원본으로 바꿔 길이와 전송 방식을 다시 쓴다. 기본 한도의 Rust 추출기가 이 큰 파일도 받아들였고 같은 후보의 파일과 서명 원문을 확인했다. 두 묶음은 size의 raw와 normal, 해시는 rawDigest와 encodedDigest로 구분한다.

1. 앱을 멈추고 전용 경로에 큰 파일을 넣었다. 재시작 뒤 내장 A와 순번 0, 빈 실패 보고를 확인하고 버튼을 눌렀다. 파일이 남지 않았다.
2. 같은 후보를 작은 파일로 다시 넣었다. B의 첫 화면에서 순번 1과 시험 상태를 확인하고 버튼을 누른 뒤 준비 신호로 정상 확정했다. 다음 시작도 B였다.
3. 잘못된 서명, 재전송, JS 예외, 시작 시간 초과, 준비 전 중단, 정상 복구, 여백 변경과 상태 손상을 포함해 앱마다 23장의 화면 및 상태를 보관했다. [재검사](../../../../packages/cli/scripts/verify-ota-limit.mjs)에서 앱마다 변형 20건을 거부했다. [실행 파일 대조](binaries.jsonl)는 Android 공유 라이브러리와 iOS 실행 파일에 NUL 종료 설정이 한 번만 들어 있는지 검사하고 두 바이트열의 SHA-256을 남겼다.

```sh
node packages/cli/scripts/verify-ota-limit.mjs spec/internal/evidence/d04-preview-limit-2026-12-29
```

다시 수집하려면 전용 AVD와 Simulator, SPINON_SIM_DEVICE_SET, idb 소켓을 준비한다. OUT은 빈 디렉터리여야 하며 단말별 앱과 개발 서명 자료는 이 디렉터리에만 둔다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-ota-app.mjs "$OUT/$bundler" "$ANDROID" "$IOS" "$SOCKET" "$bundler" limit
done
node packages/cli/scripts/verify-ota-limit.mjs "$OUT" --binaries
node packages/cli/scripts/verify-ota-limit.mjs "$OUT"
```

앱 전용 디렉터리에 복사한 파일을 사용했다. 모바일 네트워크 사용량, 실제 기기, 운영 서버, OS가 최종 픽셀을 표시한 시점은 측정하지 않았다.
