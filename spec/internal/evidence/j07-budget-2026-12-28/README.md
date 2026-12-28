# J07 · 메모리 본문과 폼 변경

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/j07-body-budget.md) · [API](../../../api/js-session.md#바이너리와-읽기-스트림) · [입력](../../../../packages/cli/scripts/budget-input.jsx) · [검사](../../../../packages/cli/scripts/check-budget.mjs)

Node 24.20.0, React 19.2.8, Chrome 159, Android 17 API 37 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 실행한다. 실험 패키지는 루트와 별도의 잠금 파일이 있다.

```sh
(cd spikes/js-compat && bun install --frozen-lockfile --ignore-scripts && node --test *.test.mjs)
for bundler in vite rspack
do
  node packages/cli/scripts/check-budget.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler"
  node packages/cli/scripts/check-network.mjs "$OUT/$bundler-http" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler"
done
```

|번들러|웹|Android|iOS|
|---|---|---|---|
|Vite 8.3.1|[17](vite/web-result.json)|[17](vite/android-result.json)|[17](vite/ios-result.json)|
|Rspack 2.2.7|[17](rspack/web-result.json)|[17](rspack/android-result.json)|[17](rspack/ios-result.json)|

세 환경에서 같은 버튼을 누르고 17개 판정의 완료 또는 첫 실패 위치를 화면 트리로 읽었다. 웹은 초과 사례도 받아들였다. 모바일은 한도 안팎의 한글과 보조 평면 문자, native 줄바꿈, 4,096개와 4,097개 항목, 원본 요청 보존, 폼 교체와 직렬화, 파일을 삭제한 뒤 작은 폼을 다시 읽는 경로를 검증했다. 각 폴더에 빌드 해시와 단계별 화면 및 JSON을 함께 남겼다.

[추가 검사](../../../../spikes/js-compat/body-budget.test.mjs)는 입력 뷰의 복사 시점, 고정 버퍼의 실제 길이, 무한 반복자의 정리, 중복을 포함한 교체 실패, URL 인코딩과 multipart 소비 뒤 오류를 확인했다. JSON 변환과 줄바꿈·인용부호 치환에서 큰 임시 바이트 배열을 만들기 전에 크기를 검사하도록 보완했다. 별도의 실험 의존성을 설치하기 전에는 Vite를 찾지 못해 한 파일을 로드하지 못했고 해당 잠금 파일로 설치한 뒤 47개가 통과했다.

[HTTP 검사](../../../../packages/cli/scripts/check-network.mjs)는 Vue 앱에서 웹 98개, Android와 iOS 각각 121개 및 앱 복귀를 [Vite](vite-http/android-resume.json)와 [Rspack](rspack-http/ios-resume.json)에서 확인했다. 한도 초과 네트워크 요청을 거절하고 응답과 송신 도중 취소하는 기존 동작을 함께 대조한다. 실파일 선택, 프로세스 최대 메모리와 실기기 부족 상황은 여기에서 검사하지 않았다.
