# J13 · 서명한 모듈의 실행과 재시작

2026-12-28 · 0.1.0-draft · [비교 계획](../../../../plan/j13-signed-graph.md) · [API와 제한](../../../api/js-modules.md#서명한-모듈의-수명) · [복구 계약](../../../api/ota-recovery.md)

[공통 입력](../../../../spikes/js-compat/module-cycle.mjs)의 main, shared, lazy, nested, bad 바이트 5개를 [웹](web.txt), [모바일 로컬](mobile.txt), [서명한 폴더](folder.txt), [서명한 SPU1](stream.txt)에서 대조했다. 웹과 로컬의 번들러 출력 네 조합도 해시가 일치했다. Chrome 159와 Node 24.20.0은 초기 shared → main, 첫 요청 뒤 lazy, 값 42, 한글과 예외 공유를 확인했다.

- Vite 8.3.1과 Rspack 2.2.7 각각의 React B를 설치했다. 처음과 복구 후 합성 버튼 입력으로 B에서 B+로 바뀌었다. C 예외, D 시간 초과, E 시작 중단과 B의 실패를 거쳐 A로 돌아갔다.
- F는 [검사기](../../../../spikes/js-compat/verify-ota.mjs)가 공통 모듈 5개와 시작 코드 boot 하나로 따로 만든 그래프다. 매 실행에서 새 개발 키로 서명했다. 설치 직후와 새 프로세스에서 [실제 V8 검사](../../../../spikes/js-compat/ota-checks.inc)를 통과했다. 폴더 실험에서 새 프로세스를 열기 전 F 원본을 지웠다. SPU1 실험에서는 기기에 F 발행 폴더를 복사하지 않았다.
- Android 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 시뮬레이터, 두 번들러, 두 수신 경로, 시도 10·11의 총 16회다. 매번 초기 지연 상태, 순환과 중첩, 모듈 URL, 같은 네임스페이스와 예외를 확인했다. 모바일에서는 누락된 모듈·다른 출처의 지정자·지원하지 않는 속성·일반 스크립트에서 요청한 import가 TypeError였다.
- 전송 중단과 잘못된 서명은 설치하지 않았다. 각 조합에서 서버가 한 번 거절한 후 실패 4건을 수락했고 대기 건수는 0이었다. 웹은 일반 HTTP 모듈을 사용한다. 비교 중 앱의 표시 완료와 준비 신호는 검사기가 보냈다. 실기기 GPU의 첫 표시나 운영 배포를 판정하지 않았다.

## 재현

[빌드 환경](../../../../spikes/js-compat/README.md)과 별도 기기 집합을 사용한다. [실행 파일 해시](runner-sha256.txt), [Android](android.gn)와 [iOS](ios.gn) 설정을 보존했다. 세션 실행 파일은 GPU 기능을 끈 기본 라이브러리를 사용한다. 별도 GPU 빌드의 라이브러리를 사용한 첫 시도에서 iOS의 Metal 심벌을 링크할 수 없었다. 파일 비교는 해시 JSON 행만 선택해 모바일 상태 출력인 cycle=ok를 분리했다.

```sh
set -eu
(cd spikes/css-bundler && bun install --frozen-lockfile --ignore-scripts)
cargo build --locked --release -p spinon-ffi --target aarch64-apple-ios-sim --target aarch64-linux-android
bash spikes/js-compat/build-engine.sh "$OUT/bin" "$CARGO_TARGET_DIR"
node spikes/js-compat/verify-module-web.mjs > "$OUT/web.txt"
node spikes/js-compat/verify-modules.mjs "$OUT/bin" "$DEVICE_SET" "$IOS_UDID" "$ANDROID_SERIAL" > "$OUT/mobile.txt"
node spikes/js-compat/verify-ota.mjs "$OUT/bin" "$DEVICE_SET" "$IOS_UDID" "$ANDROID_SERIAL" > "$OUT/folder.txt"
node spikes/js-compat/verify-ota.mjs "$OUT/bin" "$DEVICE_SET" "$IOS_UDID" "$ANDROID_SERIAL" --stream > "$OUT/stream.txt"
node spikes/js-compat/check-signed-modules.mjs "$OUT"
```

기록만 대조하려면 [결과 검사기](../../../../spikes/js-compat/check-signed-modules.mjs)에 이 디렉터리를 전달한다.
