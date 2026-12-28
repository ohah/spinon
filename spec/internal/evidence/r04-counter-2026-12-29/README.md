# R04 · 작은 화면 네 구현

2026-12-29 · 0.1.0-draft · [사전 입력과 판정](../../../../plan/r04-counter.md) · [앱과 빌드 명령](../../../../benchmarks/counter/README.md) · [소스 해시](sources.sha256) · [다시 집계한 결과](summary.json)

macOS ARM64에서 비어 있는 작업 폴더에 앱 소스를 복사해 npm ci, XcodeGen과 pod install --deployment, Gradle과 Xcode Release 빌드를 수행했다. 스피논은 CLI의 문서 프로덕션 빌드로 Vite 8.3.1, React 19.2.8을 사용했다. 비교 앱의 [npm 잠금 파일](../../../../benchmarks/counter/package-lock.json)과 [CocoaPods 잠금 파일](../../../../benchmarks/counter/ios/Podfile.lock)은 새 설치 후에도 같았다. Android는 17 API 37.1 ARM64 AVD, iOS는 iPhone 17 Pro iOS 26.2 Simulator다.

| 구현 | Android 단계와 세 행 화면 | iOS 단계와 세 행 화면 |
| --- | --- | --- |
| 플랫폼 기본 | [Views 12단계](android/views/run.json) · [화면](android/views/4.png) | [UIKit 10단계](ios/views/run.json) · [화면](ios/views/4.png) |
| React Native 0.89.1 Fabric·Hermes | [12단계](android/fabric/run.json) · [화면](android/fabric/4.png) | [10단계](ios/fabric/run.json) · [화면](ios/fabric/4.png) |
| ReactLynx 0.130.2 · SDK 4.3.0 | [12단계](android/lynx/run.json) · [화면](android/lynx/4.png) | [10단계](ios/lynx/run.json) · [화면](ios/lynx/4.png) |
| 스피논 V8·GPU | [12단계](android/spinon/run.json) · [화면](android/spinon/4.png) | [10단계](ios/spinon/run.json) · [화면](ios/spinon/4.png) |

## 결과

- 8개 실행 모두 첫 화면과 9번의 입력에서 0, 0, 1, 2, 3, 3, 2, 1, 0, 0을 확인했다. Android는 추가로 접근성 ACTION_CLICK을 두 번 호출해 각각 1과 0을 확인했다. iOS에서는 OS가 보고한 버튼 영역의 중심을 눌렀다. iOS 직접 접근성 활성화, VoiceOver·TalkBack의 발화는 확인하지 않았다.
- 화면 88개에서 각 숫자와 행의 접근성 이름·순서, 버튼 역할과 활성 상태를 대조했다. 영역의 최대 오차는 0 논리 단위다. 글자색에 가까운 픽셀의 마스크는 한 구현 안에서 네 숫자, 버튼 두 개, 행 세 개가 모두 구별됐고 같은 값이 다시 나타날 때 일치했다. 지운 행에는 어두운 픽셀이 없었다. 글꼴이나 전체 화면 픽셀의 구현 간 일치는 요구하지 않았다.
- 설치된 Android APK와 iOS 실행 파일을 빌드 산출물과 대조했다. Fabric과 ReactLynx의 포함 번들 해시도 기록했다. Lynx의 두 플랫폼 번들 해시는 일치했다. 검사기는 삭제 누락, 입력 좌표 변경, 잘못된 이름·역할·영역·순서, 액션 실패 등 의도적으로 변형한 사본을 거부한다.

## 수정과 한계

- 처음에는 iOS Fabric의 C++ 기호가 연결되지 않았다. 해당 앱에 libc++를 연결했다. Lynx는 CocoaPods의 정리 단계에서 중복 이름의 내부 헤더가 빠졌고 React Native의 C++20 설정에서는 typeof를 인식하지 못했다. Podfile에서 기존 설치 옵션을 유지하면서 원본을 보존하고 Lynx에 GNU C++20을 적용했다. Xcode 26.2에서 이전 API 사용 관련 두 경고의 오류 승격만 조정했다. SDK 원본은 수정하지 않았다.
- Android ReactLynx의 텍스트는 일반 화면 검사에서 누락돼 실제 뷰에 노출했다. 접근성 탐색을 [앱 실행 후에 켜면](initial/late.txt) 버튼 두 개가 일반 그룹으로 나타났다. 같은 빌드에서 [탐색을 먼저 켜고 시작하면](initial/before.txt) 버튼과 클릭 동작을 얻었다. SDK는 뷰를 만드는 시점에 접근성 처리를 연결한다. 최종 대조에서는 모든 Android 앱을 탐색을 켠 상태로 시작했다. 매 관찰 후에는 탐색이 꺼진 것을 확인했다. 일반 uiautomator에서 Fabric의 자식 텍스트를 함께 읽는 경우와 중요한 접근성 항목만 수집한 결과를 구분한다.
- [예비 실행의 iOS 스피논 화면](initial/ios-spinon.png)은 실행 명령 약 2초 뒤 앱 영역이 검었다. 나중에 같은 실행에서 버튼이 나타났다. 최종 수집기는 버튼 노출을 기다린 뒤 비교한다. 초기 빈 화면의 원인과 발생 빈도는 미확정이다. 예비 수집기의 simctl 옵션 위치와 임시 경로 별칭 비교도 바로잡았다.
- 이 기록은 R04의 카운터만 다룬다. 실기기 초기 표시·반응 시간·메모리·전력과 100·1000개 트리, S09·U12·D07 성능 비교는 남아 있다.

```sh
d=spec/internal/evidence/r04-counter-2026-12-29
shasum -a 256 -c "$d/sources.sha256"
node benchmarks/counter/verify.mjs "$d"
```
