# J07 · 모바일 세션의 본문 합계

2026-12-28 · 0.1.0-draft · [사전 판정](../../../../plan/j07-session-bodies.md) · [API와 한계](../../../api/js-session.md#모바일-세션의-본문-합계) · [앱](../../../../packages/cli/scripts/session-bodies-input.jsx) · [검사](../../../../packages/cli/scripts/check-budget.mjs)

Node 24.20.0, React 19.2.8, Chrome 159, Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 실행했다. [준비](../../../../spikes/js-compat/README.md) 후 전용 기기를 사용한다.

```sh
(cd spikes/js-compat && bun install --frozen-lockfile --ignore-scripts && node --test *.test.mjs)
for bundler in vite rspack
do
  node packages/cli/scripts/check-budget.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" session
  node packages/cli/scripts/check-budget.mjs "$OUT/$bundler-single" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler"
  node packages/cli/scripts/check-network.mjs "$OUT/$bundler-network" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler"
done
bash spikes/js-compat/build-engine.sh "$OUT/pool" --body-pool
xcrun simctl --set "$SPINON_SIM_DEVICE_SET" spawn "$UDID" "$OUT/pool/ios-body-pool"
tmp=$(adb -s "$AVD" shell mktemp -d /data/local/tmp/spinon-pool.XXXXXXXX)
adb -s "$AVD" push "$OUT/pool/android-body-pool" "$tmp/runner"
adb -s "$AVD" shell chmod 700 "$tmp/runner"
adb -s "$AVD" shell "$tmp/runner"
adb -s "$AVD" shell rm "$tmp/runner"
adb -s "$AVD" shell rmdir "$tmp"
```

|빌드|Chrome|Android|iOS|네트워크 회귀|
|---|---|---|---|---|
|Vite 8.3.1|[18](vite/web-result.json)|[18](vite/android-result.json)|[18](vite/ios-result.json)|[98·121·121](vite/network.txt)|
|Rspack 2.2.7|[18](rspack/web-result.json)|[18](rspack/android-result.json)|[18](rspack/ios-result.json)|[98·121·121](rspack/network.txt)|

- 시작과 결과의 PNG와 트리 JSON, 각 실행의 build.json에 해당하는 기기·빌드·파일 해시는 번들러 디렉터리에 두었다. individual.json은 개별 한도 17개 회귀다. 웹은 64 MiB를 넘어도 추가 생성과 폼 변경에 성공하고 모바일은 RangeError로 중단해야 통과한다.
- 8 MiB를 한 단위로 둔다. Blob 두 개, 요청 한 개, 응답 세 개, 한 단위에서 1바이트가 모자라는 File, 1바이트 Blob으로 일곱 단위를 채운다. 이름 1바이트를 포함한 파일을 폼에 담아 여덟 단위를 채운다. 초과, 원본 보존, 이전, 폼 삭제 후 요청 복제, 복제본과 원본의 처음·끝 바이트를 확인한다.
- Node 50개 중 본문 검사는 [시험 전용 합계 계산](../../../../spikes/js-compat/body-ledger.mjs)을 주입한다. 수신 한도 오류가 전송을 취소하는지, 복제 두 갈래 중 한쪽 분량만 남았을 때 둘 다 거절하고 임시 할당을 해제하는지 포함한다.
- [별도 시험 실행 파일](../../../../spikes/js-compat/body-pool.cc)은 [모바일과 같은 코드](../../../../native/v8/src/spinon_body_pool.h)에 실제 V8 객체로 슬롯을 채운다. 65,536개를 보유할 때 다음 할당 거부, 소유자와 크기 오류, 한 개를 남기고 수거한 뒤 용량 회복을 [Android](android-pool.txt)와 [iOS](ios-pool.txt)에서 10회씩 확인했다. [바이너리 해시](pool.sha256), [Android 설정](android.gn), [iOS 설정](ios.gn)을 함께 보존했다. 저메모리 알림은 이 시험에서만 사용했다.
- 기본 Rust 세션 라이브러리를 고정 NDK로 다시 빌드해 run-session.mjs로 [Android](android-session.txt)와 [iOS](ios-session.txt)의 기존 입력을 대조했다. GPU 정적 라이브러리로 처음 연결했을 때 Metal 심벌이 없었고 Android 도구 체인 지정 전에는 C 컴파일러를 찾지 못했다. 이 두 빌드는 판정에서 제외했다.
- 위 수치는 프로세스 메모리 측정이나 실기기 가용 메모리 보장이 아니다. [실파일 선택](../j07-picker-2026-12-28/README.md)은 합계 변경 전 별도 실행이었다.
