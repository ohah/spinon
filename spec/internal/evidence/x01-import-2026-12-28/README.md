# X01·C02 · 로컬 CSS와 서명한 변경

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/x01-style-import.md) · [그래프 계약](../../0134-style-import.md) · [내장 앱](../../../../packages/cli/scripts/check-embedded.mjs) · [서명 앱](../../../../packages/cli/scripts/check-ota-app.mjs)

Node 24.20.0과 React 19.2.8, Chrome 159, Android 17 API 37 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 실행했다. 전용 가상 기기와 소켓을 지정한다. 결과 폴더는 실행마다 새로 만든다.

```sh
for bundler in vite rspack
do
  for pad in 28 44
  do
    node packages/cli/scripts/check-embedded.mjs "$OUT/$bundler-$pad" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" "$pad" imports
  done
  node packages/cli/scripts/check-ota-app.mjs "$OUT/$bundler-ota" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" styles
done
node --test packages/cli/test/graph-import.test.mjs packages/cli/test/graph-font.test.mjs
cargo test --locked --lib -p spinon-ffi --features cli-document-preview,ota-preview
```

## 내장 앱

app.css는 base.css와 theme.css를 순서대로 가져온다. base.css에서 지정한 7px을 theme.css가 가져온 spacing.css가 덮는다. HTML에서는 네 파일의 실제 요청을 확인했다. 모바일에서는 참조 순서와 파일별 내용 해시, 네이티브 실행 파일에 포함된 바이트를 검증했다. 각 실행의 웹 2단계와 두 모바일의 3단계씩 총 32단계에서 처음에 0이고 탭으로 두 번 가져온 뒤와 모바일 복귀 시에는 1인 모듈 실행 수를 확인했다.

|번들러|Chrome과 iOS의 x|Android x와 배율|그래프|
|---|---|---|---|
|Vite 8.3.1|[28](vite-28/web-initial.json) → [44](vite-44/ios-resumed.json)|[74](vite-28/android-tap.json) → [116](vite-44/android-tap.json), 2.625배|[28](vite-28/android-manifest.json) · [44](vite-44/android-manifest.json)|
|Rspack 2.2.7|[28](rspack-28/ios-initial.json) → [44](rspack-44/web-tap.json)|[74](rspack-28/android-initial.json) → [116](rspack-44/android-resumed.json), 2.625배|[28](rspack-28/ios-manifest.json) · [44](rspack-44/ios-manifest.json)|

두 번들러의 세 플랫폼에서 변경한 스타일은 모두 spacing.css 한 개다. 화면 이동 거리는 16 논리 픽셀이다. JSON과 같은 이름의 PNG는 해당 시점의 화면이다.

## 서명 앱

[Android Vite](vite-ota/android/result.json) · [iOS Vite](vite-ota/ios/result.json) · [Android Rspack](rspack-ota/android/result.json) · [iOS Rspack](rspack-ota/ios/result.json)

앱마다 21단계에서 시작 상태와 버튼 위치, 지연 모듈 실행, 시도 번호와 실패 보고를 대조한다. 내장 A는 28px, 서명한 B와 재시작, 변조·재전송 거절, C 예외와 D 시간 초과, E 중단 후 복구는 44px이다. F는 B의 JS를 재사용해 화면 글자가 B와 B+로 유지되고, 위치만 36px로 바뀐다. 각 결과의 graphs.F.transfer와 next·next-tap에서 객체 한 개 전송과 high-water 9, 시작 상태 해제를 확인할 수 있다. 저장소 손상 뒤에는 내장 A로 돌아온다.

F 전송은 Vite에서 객체 네 개 재사용과 Android 2,494바이트, iOS 2,486바이트였다. Rspack에서는 객체 다섯 개 재사용과 Android 2,878바이트, iOS 2,870바이트였다. 네 실행에서 spacing.css만 바뀌었다. 서명과 매니페스트를 포함한 SPU1 전체 크기다.

검토에서 하위 스타일이 없는 App.css에 URL을 남길 수 있어 참조 누락 위험이 있었다. TTF 분리 후 미지원 URL과 이스케이프를 거부하도록 [빌드](../../../../packages/cli/src/graph-font.mjs)와 [해석기](../../../../crates/spinon-ffi/src/runtime_gpu/ffi/embedded/style.rs)를 보완했다. 거절 동작은 [빌드 입력](../../../../packages/cli/test/graph-import.test.mjs)과 [변형한 그래프](../../../../crates/spinon-ffi/src/runtime_gpu/ffi/embedded.rs)로 확인했다. 위 비교에 사용한 스타일은 이 표기를 포함하지 않는다.

개발용 서명과 앱 전용 파일을 사용했다. 운영 키와 배포 서버, 공개 CSS 호환성, 실기기 동작은 확인하지 않았다.
