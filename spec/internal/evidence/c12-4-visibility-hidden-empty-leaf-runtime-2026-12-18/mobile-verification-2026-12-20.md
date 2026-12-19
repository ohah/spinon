# C12.4 · 빈 div 가시성 검증

2026-12-20 KST 실행. [계약 0058](../../0058-c12-4-stacking-context.md)의 제한된 Block/Flex 화면에서 숨긴 빈 div 하나가 차지하는 자리는 유지되고, 뒤에 있는 초록색 요소가 보인다. 스냅샷의 좌표 판정에서는 숨긴 요소를 제외한다. 기기 터치 전달 전체는 검증하지 않았다. [구현과 반례 검토](implementation-runtime-review-20-pass09.md)

| 환경 | 장면 판정 | 프레임 최대 오차 | 실제 표면 색 | 동일 호스트 복구 |
| --- | --- | --- | --- | --- |
| Android API 37.1, 16 KiB AVD, ANGLE/SwiftShader | [26/26](android-matrix.log) | 0 CSS px | [PixelCopy 22장면·23/23](android-pixels.json) | 26 유지 → 30 준비 |
| iPhone 17 Pro, iOS 26.2 Simulator, Xcode 26.2 | [26/26](ios-matrix.json) | 0 CSS px | [Metal 9/9](ios-pixels.json) | 77 유지 → 81 준비 |

각 행렬의 77개 입력 노드에서 지원 22장면과 기대 거부 4장면이 일치했다. 지원 장면 67개 노드 중 66개 프레임과 `display:none` 영 프레임 하나를 검사했다. 허용 오차는 0.5 CSS px다. 보조 페인트 순서 관측 21건은 Chrome과 일치했다. 두 플랫폼의 행렬 입력 SHA-256과 비교값은 [실행 정보](verification.json)에 있다. [Android 숨김 장면](android-hidden.png)은 화면 표면을 직접 복사한 결과다. iOS는 합성기에 제출하기 전 CAMetalLayer 텍스처에서 읽었다. 채널 오차는 양쪽 모두 0이었다.

숨긴 요소에 자식을 붙이면 가시성 오류 `-11`로 거부됐다. 양쪽 모두 직전 정상 장면을 그렸으며 자식을 제거한 뒤 새 revision의 레이아웃이 준비됐다. 표면 색은 유지된 장면에서 읽었다. 복구한 다음 revision의 별도 표면 표본은 없다.

## 실패 재현과 수정

- 숨긴 노드가 없는 불투명도 그룹을 잘못 허용하던 경로를 고쳤다. C12.4에서는 거부하고 C19.2에서는 같은 입력의 실제 합성 결과를 검사한다. [프로필 경계와 대조군](opacity-profile-review-2026-12-20.md)
- [첫 iOS 실패 발췌](ios-initial-failure.log)에서 첫 화면 크기 등록이 초기 환경 설정을 무효화했다. fixture 준비 없이 빈 문서가 표시돼 검은색을 읽었다. 초기화 완료 뒤 표시 요청과 렌더러 생성을 허용하고 로그의 순서까지 검사했다. [최종 로그](ios-metal.log) · [초기화 검토](metal-runtime-review.md)
- [표본 좌표 검사](coordinate-pairs-runtime-review.md)는 다중 표본 변환식과 잘못된 FFI 입력을 따로 확인한다. iOS 앱은 단일 표본 요청을 사용한다.

## 재현과 한계

- 행렬은 저장소 루트의 `node tools/css-reference/compare-c12-4-runtime-matrix.mjs <파일>`에 위 Android 로그 또는 iOS JSON을 넣어 재검사할 수 있다. [Chrome 소형 대조군](../c12-4-visibility-hidden-empty-leaf-precomparison-2026-12-18/README.md)과 전체 행렬의 기준은 별개다.
- [소스 해시](source.sha256)는 전송 후보의 변경 소스와 주요 입력을 고정한다. 공유 작업 폴더의 HEAD는 빌드 출처로 사용하지 않았다. Android와 iOS 행렬은 이후 한글화한 주석과 Metal 전용 다중 좌표 함수 정리 전의 빌드다. 두 파일의 이전 해시도 기록했다. 두 행렬에서 Metal 전용 기능은 비활성이고 Android는 Swift를 컴파일하지 않는다. 마지막 iOS 표면 검사는 두 변경을 포함한다.
- Rust 1.100.0, 단일 작업, 테스트 스택 32 MiB에서 렌더러 두 패키지 143건, 런타임 5건, 가시성 10건, FFI 14건이 통과했다. 호스트에서 V8 앱이 필요한 3건은 제외했다. Node 24.20.0으로 `node --test --test-concurrency=1 tools/css-reference/c12-4-*.test.mjs` 37건이 통과했다.
- `cargo fmt --all -- --check`와 두 렌더링 패키지 및 Metal 검증 기능을 켠 FFI의 `cargo clippy --frozen -j 1 --all-targets --no-deps -- -D warnings`가 통과했다. 다섯 패키지로 넓히면 변경 밖의 `raw_style.rs`와 Grid의 두 테스트 함수에 경고가 남는다. 전체 워크스페이스 통과 판정은 하지 않는다.
- [기능별 빌드](cargo-inspection.json)는 macOS arm64 debug rlib의 `nm -g` 및 `strings` 결과다. 기본·제품 GPU에서 C12.4 검증 심볼과 `c124-root` 문자열은 없었다. 일반 검증 빌드에서는 심볼 2개, Metal 검증 빌드에서는 5개와 해당 문자열이 확인됐다.
- 실기기, Release 앱, 전체 WPT, 전체 CSS 지원을 판정하지 않는다. 이 실행에서는 Tailnet 제공본과 GitHub Pages를 배포하지 않았다.
