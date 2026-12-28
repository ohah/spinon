# U12 · 가상 기기에서 네 앱의 콘텐츠 전환 비교

2026-12-29 · 0.1.0-draft · [사전 판정](../../../../plan/u12-expanded.md) · [비교 계획](../../../../docs/plans/benchmark.md) · [빌드와 수집 절차](../../../../benchmarks/expanded/README.md) · [준비한 파일의 해시](inputs.sha256) · [시간 표본과 집계](summary.json)

## 환경과 입력

macOS ARM64에서 Android 17 API 37.1 ARM64 AVD(1080×2400, 420dpi)와 iPhone 17 Pro iOS 26.2 Simulator(1206×2622)를 사용했다. Xcode 26.2의 arm64 Release와 Gradle 9.4.1의 Android Release로 빌드했다. 스피논은 5c3f5f088의 앱 빌드 경로, React 19.2.8과 Vite 8.3.1, V8 7b50b62cb18f28617959e8452e2cd18195b38bcf, 기본 우선순위와 문서 GPU 렌더러를 사용했다. [Android](spinon-android.json)와 [iOS](spinon-ios.json)의 출력 파일을 기록했다. 비교 앱 버전과 빌드 설정은 [R04](../r04-counter-2026-12-29/README.md)와 같다. 잠금 파일을 포함해 준비한 47개 파일 중 46개는 작업 폴더와, 수집기는 실제 호출한 저장소 파일과 대조했다. 생성 폴더에 남은 이전 수집기 사본은 호출하지 않았다.

2,000개 중 처음 8행, 다음 8행, red 200건의 첫 8행, 글 8줄, 200만 번의 계산 결과 787934와 검색 행, 처음 8행 순으로 전환했다. 같은 192×192 PNG를 48×48로 표시했다. 아래는 첫 회차의 원본이다. 2와 3 폴더에는 동일한 구조로 실행 순서를 바꾼 원본이 있다.

| 구현 | Android | iOS |
| --- | --- | --- |
| Android Views와 UIKit | [행과 탭](1/android/views/run.json) · [검색](1/android/views/2.png) | [행과 탭](1/ios/views/run.json) · [검색](1/ios/views/2.png) |
| React Native 0.89.1 Fabric과 Hermes | [행과 탭](1/android/fabric/run.json) · [글](1/android/fabric/3.png) | [행과 탭](1/ios/fabric/run.json) · [글](1/ios/fabric/3.png) |
| ReactLynx 0.130.2와 Lynx 4.3.0 | [행과 탭](1/android/lynx/run.json) · [계산](1/android/lynx/4.png) | [행과 탭](1/ios/lynx/run.json) · [계산](1/ios/lynx/4.png) |
| 스피논 | [행과 탭](1/android/spinon/run.json) · [복귀](1/android/spinon/5.png) | [행과 탭](1/ios/spinon/run.json) · [복귀](1/ios/spinon/5.png) |

## 실패와 재측정

- 첫 ReactLynx 입력에서 [Android 로그](initial/lynx-failure.log)에 image 등록이 없어 삽입 실패가 남았다. [Android](initial/android/run.json)는 매번 헤더와 버튼 두 개만 보고했고 [iOS](initial/ios/run.json)는 열 개 모두 보고했다. [Android 첫 화면](initial/android/0.png)과 [iOS 첫 화면](initial/ios/0.png)을 포함한 32장에서 이미지 위치 다섯 지점이 모두 흰색이었다. 비교 셸에 [Android 이미지 동작](../../../../benchmarks/expanded/LocalImage.java)과 [iOS 이미지 로더](../../../../benchmarks/expanded/LocalImage.swift)를 연결했다. 수정 전 실행과 검사기 확인용 실행은 집계에서 제외했다.
- 05시 37분 43초부터 05시 43분 48초까지 한국 시각으로 세 회차를 연속 수집했다. 24개 프로세스, 360회 탭, 384장, 접근성 항목 3,840개였다. 같은 앱에서 실행 파일과 해당하는 JS 번들, Android 관찰기 해시는 회차별로 일치했다. 헤더·버튼·행의 최대 영역 오차는 0 논리 단위였다. 글자 마스크는 같은 앱의 같은 상태에서 회차 간에도 같았다. 구현 간 글꼴이나 전체 픽셀 일치까지 비교하지 않았다.
- 검사기는 행·역할·순서·시간 등을 변조한 240개와 회차 순서, 파일·번들·관찰기 해시, 프로세스 번호 변조 5개를 거부했다. 시간은 호스트에서 탭 명령 직전부터 변경된 헤더를 OS가 보고할 때까지다. Android의 별도 관찰기 실행과 대기, iOS의 idb 호출이 포함된다. 각 전환별 3회씩 3개 회차의 원본과 중앙값, 최근접 순위 p95(9개 중 최댓값)를 밀리초로 저장했다.
- 픽셀 표시 완료와 주사율, 자원 사용량, 미세한 입력 지연 차이는 미측정이다. 스크롤·회전·IME 입력·외부 CPU 부하와 동시 입력, 실기기 측정도 남았다. 이 진단에서 순위를 내지 않는다.

## 저장 자료 재검사

```sh
p=spec/internal/evidence/u12-expanded-2026-12-29
node benchmarks/expanded/verify-initial.mjs "$p/initial"
node benchmarks/expanded/verify.mjs "$p" | cmp - "$p/summary.json"
out=$(mktemp -d)
node benchmarks/expanded/prepare.mjs "$out/work"
root="$PWD"
(cd "$out/work" && shasum -a 256 -c "$root/$p/inputs.sha256")
```
