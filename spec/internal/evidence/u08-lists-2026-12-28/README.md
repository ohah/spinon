# U08·X16 · 두 모바일 플랫폼의 단순 목록

2026-12-28 · [비교 계획](../../../../plan/u08-accessible-lists.md) · [문서 컨트롤](../../0109-document-controls.md) · [첫 출석 기록 실행](../x16-html-2026-12-28/README.md)

전용 Android 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에 두 번들러의 프로덕션 빌드를 설치했다. 동일한 앱 JS, 소스맵, 셸 해시를 대조하고 입력·저장·중복 저장 차단·초기화를 확인했다.

- Android의 [Vite 이전](android-vite/before.txt)과 [Rspack 이전](android-rspack/before.txt)은 참가자 문단만 보였고 목록 개수에서 실패했다. [Vite 수정 후](android-vite/after.txt)와 [Rspack 수정 후](android-rspack/after.txt)는 UiAutomation이 ListView 1행 1열과 행 번호 0을 보고했다. 처음과 링크를 통한 초기화 뒤에는 목록이 없었다. [Vite](android-vite/result.json)와 [Rspack](android-rspack/result.json)에서 일반 터치도 확인했다.
- iOS의 [Vite 전체 조회](ios-vite/group.json)와 [Rspack 전체 조회](ios-rspack/group.json)는 list 역할의 AXGroup을 내보냈다. idb의 전체 조회에서는 그룹 자식 배열이 비어서 최초 문단 검사에 실패했다. [Vite 좌표 조회](ios-vite/saved.json)와 [Rspack 좌표 조회](ios-rspack/saved.json)에서 목록 중앙의 AXStaticText와 기존 문단의 이름 및 영역이 같았다. rowAtCenter는 전체 조회와 별개로 describe-point가 반환한 값이다. 전체 탐색 순서나 VoiceOver의 발화를 이 값으로 판정하지 않는다.
- [추가 앱](rows/App.jsx)은 두 행의 순서 변경, 제거와 복원, 상호작용이 있는 별도 목록, 화면 밖 문단을 포함한다. Vite의 [Android](rows-android/1.json)와 [iOS](rows-ios/1.json)에서 각 4단계를 확인했다. iOS 두 행은 목록 높이의 1/4·3/4 좌표에서 읽었다. 화면 밖이라는 이름의 문단은 전체 조회에 없었다.
- [픽셀 비교](pixels.txt)는 Android 세로 129~2228, iOS 186~2519에서 확인했다. 20쌍 중 17쌍은 같았고 입력 직후 Android 한 쌍과 iOS 두 쌍은 편집기 안의 커서 위치에서만 차이가 났다.
- [코어에서 받은 행의 변환](../../../../crates/spinon-ffi/src/runtime_gpu/ffi/controls/list.rs)과 [혼합 콘텐츠 검사](../../../../crates/spinon-ffi/src/runtime_gpu/ffi/controls/list/tests.rs)를 함께 확인한다. TalkBack·VoiceOver와 실기기, 일반 중첩 목록에 대한 판정은 남아 있다.

## 재검사

저장소 루트에서 보존한 결과를 검사한다. 픽셀 비교는 macOS를 사용한다.

```sh
d=spec/internal/evidence/u08-lists-2026-12-28
python3 -I -S "$d/verify.py"
swift "$d/compare.swift"
cargo test --locked -p spinon-ffi --features cli-document-preview --lib
```

[출석 기록](../x16-html-2026-12-28/README.md)과 같은 방식으로 전용 기기에 쓸 프로덕션 빌드 경로 BUILD를 준비한다. Android에서 [검사 패키지](../../../../packages/cli/scripts/android-link/Inspector.java)를 사용할 때는 기존 앱이 없어야 한다. iOS에서는 IDB 실행 경로와 전용 기기의 SOCKET을 사용한다.

```sh
sh packages/cli/scripts/android-link/check.sh "$ANDROID_SERIAL" "$BUILD" "$OUT/role" --lists
node packages/cli/scripts/check-record.mjs "$BUILD" "$OUT/touch" "$ID" "$SOCKET"
node packages/cli/src/main.mjs build --project "$d/rows" --platform "$PLATFORM" --bundler vite --out "$OUT/rows"
node "$d/check-rows.mjs" "$OUT/rows" "$OUT/observed" "$ID" "$SOCKET"
```
