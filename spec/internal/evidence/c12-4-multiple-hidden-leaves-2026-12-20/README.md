# C12.4 · 숨긴 빈 div가 여러 개인 장면

2026-12-20 KST · [구현 전 비교와 판정 기준](../../../../plan/c12-4-multiple-hidden-leaves.md) · [내부 계약](../../0058-c12-4-stacking-context.md) · [실행 요약과 바이너리 검사](summary.json) · [변경 소스 해시](source.sha256)

## 무엇이 달라졌나

기준 `a1712c1bb`에서는 표시되는 빈 HTML div 두 개에 `visibility:hidden`을 지정하면 두 번째에서 장면 전체가 거부됐다. `RuntimeBlockFlexStackingV1`에서 문서당 한 개로 제한하던 상태를 제거했다. 자식, 네임스페이스, 표시 억제, 위치, 유효한 프레임은 각 노드에서 계속 검사한다.

[입력](../../../../tests/fixtures/css/c12/multiple-hidden-leaves.json)의 빨강·파랑·노랑 요소를 숨기면 아래의 보라색 상자가 보인다. 세 요소는 모두 (30,30)에서 110×60 CSS px을 차지했다. 같은 부모 아래 두 개, 다른 부모 아래 한 개를 두었다. 표면에서 비교한 지점은 (75,45)이다.

| 환경 | 비교한 픽셀 | RGBA | 확인 자료 |
| --- | --- | --- | --- |
| Chrome for Testing 157.0.8103.79 · DPR 1 | (75,45) | 128,64,192,255 | [화면](chrome.png) · [프레임과 입력 대상](../../../../tests/fixtures/css/references/c12-4-multiple-hidden-leaves.json) |
| Android API 37 AVD · 배율 2.625 | (198,119) | 128,64,192,255 | [PixelCopy](android.png) · [로그](android.log) |
| iPhone 17 Pro · iOS 26.2 Simulator · 배율 3 | (226,136) | 128,64,192,255 | [전체 화면](ios.png) · [Metal 표면 로그](ios.log) |

Android는 ANGLE과 SwiftShader를 사용했다. iOS 색은 Metal 표면에서 직접 읽었다. 전체 화면 이미지는 표시 위치를 확인하는 참고 자료다. 각 로그의 노드 번호는 호스트마다 다르다. 구조와 프레임을 먼저 대조한 뒤 해당 실행의 번호로 루트, 스테이지, 보라색 요소, 분기 부모만 순서대로 그렸는지 검사했다.

## 검증 범위

- 변경 전 추가한 다섯 테스트가 모두 실패했다. 외부 네임스페이스의 기본 배치가 먼저 거부되는 경우를 분리해 작성자 스타일시트로 상자를 준 여섯 번째 테스트를 추가했다. 변경 후 여섯 건 모두 통과했다. 숨긴 형제 128개, 잘못된 후속 프레임, 다른 요소와 자식이 있는 노드, 재표시 입력도 포함한다.
- Block의 다음 요소 y=35, Flex 행의 다음 요소 x=50을 Chrome과 Rust에서 확인했다. 겹친 위치에서 Chrome의 `elementFromPoint`와 Rust의 `hit_test_css_point`는 보라색 요소를 선택했다. 모바일 OS 터치를 주입하지 않았다.
- 기존 Chrome 154 기준의 [Android 행렬](android-matrix.log)과 [iOS 행렬](ios-matrix.json)은 각각 26개 장면에서 22개 허용과 4개 예상 거부가 일치했다. 원본 노드는 77개다. 비교한 프레임 66개의 최대 오차는 0 CSS px이었다. `display:none`의 영 프레임은 별도로 검사했다. 입력 순서 비교 21건은 런타임 페인트 순서를 이용한다.
- 기존 표면 표본과 추가 장면 한 건을 합쳐 Android 23개 장면 24개 표본, iOS 10개 표본의 채널 오차는 0이었다. 기존 단일 숨김 장면에서 잘못된 변경을 거부하고 이전 리비전으로 그린 뒤 정상 상태로 복구했다.
- Android의 검증 옵션을 끈 Debug APK에서 새 장면 식별자, 진단 문자열, 추가 입력 키, 숨긴 요소 이름과 행렬 파일이 빠졌고 켠 APK에서는 확인했다. iOS Simulator 실행 파일에서 새 장면 이름과 로그, 추가 입력 키는 Metal 검증용 빌드에만 있었다. iOS의 JavaScript 입력은 별도 Documents 파일로 전달했다.
- `main`에서 내보낸 소스에 이 기능만 적용했다. Git 정보가 없는 내보내기 경로에서 iOS 행렬 수집기의 출처 기록 한 줄을 기준 커밋과 소스 트리로 대체했다. 실행·판정 코드는 동일하다.
- Rust 1.100.0에서 렌더러 147건, 런타임 5건, 가시성 10건, FFI 14건이 통과했다. 앱 V8 호스트가 필요한 FFI 3건은 기존 제외 상태다. `cargo fmt --all -- --check`와 렌더러 두 패키지 및 Metal 검증용 FFI의 Clippy가 통과했다. 다섯 패키지로 확장한 Clippy는 기존 `spinon-style/src/stylesheet_registry/raw_style.rs:75`의 `needless_bool`에서 멈췄다.
- Node 24.20.0에서 `node --test --test-concurrency=1 tools/css-reference/c12-4-*.test.mjs`로 39건이 통과했다. 생성 JavaScript가 달라지거나 잘못된 십진수 좌표와 중복 로그가 들어와도 거부한다.

### Android 검증 APK 크기

옵션을 껐다 켠 뒤 실행한 증분 Debug APK는 177,981,718바이트였다. 패키징 중간 결과만 새로 만들어 89,591,922바이트로 돌아왔다. 두 파일을 풀어 14개 항목의 경로와 SHA-256이 전부 같은지 확인했다. 압축된 항목 크기의 합은 각각 89,577,755바이트로 같았고 ZIP 안의 네이티브 라이브러리 위치가 달랐다. 모바일 실행은 앞의 증분 APK를 사용했다. 이 차이를 기능 추가 비용이나 릴리스 용량으로 해석하지 않는다.

## 재검사

저장소 루트에서 아래 명령으로 기록된 두 행렬을 다시 비교할 수 있다. 추가 장면은 `capture-c12-4-android-surface-pixels.mjs`와 `capture-c12-4-ios-metal-surface-pixels.mjs`가 검증용 앱의 표면을 읽을 때 검사한다.

```sh
dir=spec/internal/evidence/c12-4-multiple-hidden-leaves-2026-12-20
node tools/css-reference/compare-c12-4-runtime-matrix.mjs "$dir/android-matrix.log"
node tools/css-reference/compare-c12-4-runtime-matrix.mjs "$dir/ios-matrix.json"
```

자식이 있는 숨긴 부모와 상속 처리, 실기기, 배포용 앱, 전체 WPT 및 C12.4 완료 판정은 범위 밖이다.
