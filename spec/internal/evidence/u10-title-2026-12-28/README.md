# U10 · 방문 기록과 화면 제목 복원

2026-12-28 KST · 0.1.0-draft · [계획](../../../../plan/u10-title.md) · [호출 계약](../../../api/router.md#화면-제목) · [앱](../../../../packages/cli/examples/history/App.jsx)

React 19.2.8 비개발 빌드에서 처음 목록 → 상세 42 → 상세 43 → 처음 목록을 확인했다. 처음 목록은 처음의 방문 키, 주소, 두 검색 값과 해시까지 복원된 경우만 표시한다. 각 파일의 같은 디렉터리에 단계별 화면을 보존했다.

| 빌드 | Chrome 159 | Android 37.1 ARM64 AVD | iPhone 17 Pro iOS 26.2 시뮬레이터 |
| --- | --- | --- | --- |
| Vite 8.3.1 | [주소·제목·트리](vite/web/result.json) | [시스템 키](vite/android/result.json) · [접근성 서비스](vite/android-title.txt) | [가장자리](vite/ios/result.json) · [복귀 제목](vite/ios/returned.json) |
| Rspack 2.2.7 | [주소·제목·트리](rspack/web/result.json) | [시스템 키](rspack/android/result.json) · [접근성 서비스](rspack/android-title.txt) | [가장자리](rspack/ios/result.json) · [복귀 제목](rspack/ios/returned.json) |

- [웹 검사](../../../../packages/cli/scripts/check-title.mjs)는 브라우저 버튼 선택과 뒤로 가기를 사용했다. 매번 단계 1 제목 한 개와 문서 제목, 앱 문구가 일치했다. 복귀 전후 목록의 history.state가 같았다.
- [별도 Android 검사 패키지](../../../../packages/cli/scripts/android-link/Inspector.java)는 앱의 노드 참조를 공유하지 않는다. 네 화면에서 OS heading과 paneTitle이 한 개씩 있었고 이름도 일치했다. 서비스의 클릭 동작과 [일반 터치 및 시스템 키](../../../../packages/cli/scripts/check-android-back.mjs)를 별도로 확인했다.
- [iOS 검사](../../../../packages/cli/scripts/check-ios-back.mjs)는 열 단계마다 AXHeading이 하나이고 그 이름이 화면과 일치하는지 확인했다. 첫 단독 관찰에서 1.05초 뒤에는 요소를 찾지 못했다. 재실행에서는 AXApplication만 반환된 두 번의 조회 뒤 제목이 나타났다. 고정 시간만 기다리지 않고 화면이 바뀔 때까지 재조회했다.

## 제목 제거와 복구

Vite의 [비교 입력](../../../../packages/cli/scripts/title-input.jsx)을 history 예제 복사본의 App.jsx로 넣고 별도 앱을 빌드했다. [Android](reset/android.txt)의 두 속성과 [iOS 검사](../../../../packages/cli/scripts/check-title-reset.mjs)의 AXHeading 개수가 모두 1 → 0 → 0 → 0 → 1이었다. [지정](reset/유효.json), [미지정](reset/미지정.json), [중복](reset/중복.json), [공백](reset/공백.json), [복구](reset/복구.json), [파일 해시](reset/hashes.json)를 보존했다. 음성이나 포커스 이동, 실제 기기는 미검증이다.

## 재실행

전용 AVD, SPINON_SIM_DEVICE_SET과 해당 시뮬레이터의 idb 소켓이 필요하다. 새 출력 경로에서 BUNDLER를 vite와 rspack으로 한 번씩 지정한다.

```sh
for platform in android ios
do
  node packages/cli/src/main.mjs build --project packages/cli/examples/history --bundler "$BUNDLER" --platform "$platform" --out "$OUT/$platform"
done
node packages/cli/scripts/check-title.mjs "$OUT/web" "$BUNDLER"
sh packages/cli/scripts/android-link/check.sh "$AVD" "$OUT/android" "$OUT/inspection" --titles
node packages/cli/scripts/check-android-back.mjs "$OUT/android" "$OUT/and-titles" "$AVD" history
node packages/cli/scripts/check-ios-back.mjs "$OUT/ios" "$OUT/ios-titles" "$SIMULATOR" "$IDB_SOCKET" titles
```

비교 입력 빌드에서는 Android 검사에 --title-reset을 지정한다. iOS는 같은 인자 순서로 check-title-reset.mjs를 실행하며 마지막 titles 인자는 생략한다.
