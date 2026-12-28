# 크기와 교차 알림 실행 기록

2026-12-28 · 0.1.0-draft · [계약](../../0145-layout-observers.md) · [앱](../../../../packages/cli/scripts/observers/App.jsx) · [수집](../../../../packages/cli/scripts/check-click.mjs) · [배율별 기준](../../../../packages/cli/scripts/observers/reference.mjs)

[이전 Android 앱](before/android-0.json)은 관찰자가 없어 ReferenceError로 멈췄다. 구현 후 첫 Android 결과에서 크기 검사에 실패했다. [치수를 함께 남긴 재현](density/android-0.json)에서 콘텐츠 폭은 116.190475였고 패딩은 4였다. 처음 예상한 116은 배율 1의 Chrome 값이었다. 배율 2.625의 Chrome에서 테두리 2px은 1.90476px로 계산됐고 콘텐츠 폭은 116.1875였다. [보완한 비교 기준](../../../../plan/j12-observers.md)에 따라 양 축의 실제 크기를 대조했다.

Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7 프로덕션 앱에서 HeadlessChrome 159, Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator로 단계마다 화면과 트리를 수집했다. 웹은 마우스, 모바일은 버튼 가운데 화면 좌표로 입력했다. 배율별 기준도 매번 새 브라우저에서 수집했다.

| 대상 | 배율 | 참조와 빌드 정보 | 최대 콘텐츠 오차 |
| --- | --- | --- | --- |
| 웹 | 1 | [Vite](vite/web.json) · [Rspack](rspack/web.json) | 0 CSS px |
| Android | 2.625 | [Vite](vite/android.json) · [Rspack](rspack/android.json) | 0.00298 CSS px |
| iOS | 3 | [Vite](vite/ios.json) · [Rspack](rspack/ios.json) | 0 CSS px |

6개 앱에서 각 6단계를 확인했다. F는 프레임, R은 크기 뒤에 콘텐츠 폭과 높이, I는 교차율 백분율이다. 마지막 두 정수는 두 콜백의 누계다.

| 입력 | 순서 | 크기·교차 누계 |
| --- | --- | --- |
| 등록과 중복 등록 | F, R, I100 | 1·1 |
| 폭을 96px로 변경하고 절반 이동 | R, I50 | 2·2 |
| 전부 화면 밖 이동 | I0 | 2·3 |
| 전부 복귀 | I100 | 2·4 |
| 크기 관찰 해제와 교차 관찰 중단 후 폭 복원 | 없음 | 2·4 |
| 재등록 | R, I100 | 3·5 |

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-click.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" observers
done
node packages/cli/scripts/check-click.mjs "$OUT" --verify observers
node packages/cli/scripts/check-click.mjs spec/internal/evidence/j12-observers-2026-12-28 --verify observers
(cd examples/bootstrap && bun test)
```

전용 가상 기기와 SPINON_SIM_DEVICE_SET, idb_companion, agent-browser가 필요하다. 수집 때 실제 출력 해시를 비교했다. 저장본 검사는 원본 입력 해시, 빌드 목록과 해시 형식, 배율·크기·단계·접근성 트리와 PNG 헤더를 확인한다. 화면 픽셀 비교, 물리 디스플레이와 실기기 성능 측정은 하지 않았다.

[내부 JS 검사](../../../../examples/bootstrap/app.test.ts)는 장면 변경, 제출 대기, 분리, 콜백 예외와 해제, 경계 교차, takeRecords, 작업 예약 실패 후 복구와 등록 한도를 확인한다. [세션 검사](../../../../crates/spinon-runtime/src/session/tests/frames.rs)에서는 보류한 신호의 재개와 중복 제거, 관찰 중 제출이 없을 때 추가 요청이 없는지 검사했다. 호스트를 제어한 단위 검사를 실제 OS의 소비 전력이나 기기 부하에 대한 근거로 사용하지 않는다.
