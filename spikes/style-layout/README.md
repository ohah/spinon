# CSS 변환 → 레이아웃 실험

Lightning CSS 1.33.0이 CSS를 AST로 읽고, 지원하는 값만 `styles.json`으로 변환합니다. Rust 프로그램은 그 데이터를 읽어 `LayoutEngine` 경계 뒤의 Taffy 0.14.0으로 좌표를 계산합니다. 아래 R10 실행 경로는 개발용 Android/iOS 앱에만 연결하는 실험이며 제품 코어·V8 UI 트리·GPU 렌더러에 연결되지 않았습니다.

```sh
cd spikes/style-layout
mise exec -- bun install --frozen-lockfile
mise exec -- bun run build:styles
mise exec -- cargo run
mise exec -- bun run verify
mise exec -- cargo test --locked
mise exec -- cargo run --release -- --r10 402 874 3
```

현재 샘플 결과는 루트 `(0, 0, 320, 240)`, 자식 `(16, 16, 288, 208)`입니다. `flex-grow: 1` 때문에 자식은 남은 세로 공간을 채웁니다.

`--r10`은 화면 논리 크기와 배율을 받아 안정 외부 노드 ID, 고정 텍스트 측정 fixture, LTR/RTL Flex 방향, Taffy 기본 반올림과 배율별 물리 픽셀 반올림, 단일 카드 스타일 갱신과 전체 트리 재생성 비용을 출력합니다. `--spinon-r10` 앱 시작 인수는 아래 실험 빌드에서 같은 경로를 실행하고 OS 로그에 결과를 남깁니다. 기본 앱 빌드에는 Taffy 실험 코드가 들어가지 않습니다. 텍스트 폭과 줄 높이는 실제 CoreText/Android 글꼴 측정값이 아니라 측정 콜백을 확인하기 위한 합성 입력입니다.

```sh
SPINON_ENABLE_R10_EXPERIMENT=1 mise exec -- bun run build:ios-sim
SPINON_ENABLE_R10_EXPERIMENT=1 mise exec -- bun run build:android
```

기본 빌드에서 실험 인수로 앱을 시작하면 `spinon_taffy_r10_run`이 기능 비활성 상태를 반환합니다. 이 C 경계는 검증 기록에 기술되어 있으며 공개 앱 API가 아닙니다.

지원 범위는 단일 클래스 선택자, `display: flex`, 행/열 방향, 픽셀 단위의 너비·높이·패딩·간격, `flex-grow`입니다. 미지원 문법은 변환 과정에서 오류로 처리합니다. 중복 규칙, 선택자 우선순위, 상속, 변수, 반응형 규칙은 아직 없습니다. 실험 결과만으로 웹 CSS 동등성이나 실기기 성능을 주장할 수 없습니다.

다음 연결 단계에서는 이 스타일 데이터를 스피논 노드 ID와 결합하고, 플랫폼 텍스트 측정 및 변경 노드만 다시 계산하는 경로를 확인합니다.

## R11 변환 경계와 실패 진단

[검사 결과](../../spec/internal/evidence/r11-css-build-path-2026-12-27/README.md)에는 입력별 진단과 실행한 소비자가 있다. `bun run verify`는 변환기와 파일 처리만 검사한다. 같은 디렉터리에서 다음 명령을 실행하면 Rust 소비자의 오류 처리까지 확인한다.

```sh
cargo build --locked
node verify-build-path.mjs target/debug/spinon-style-layout-spike
```

- 단일 클래스마다 빈 규칙을 제외한 규칙 한 개만 받는다. 같은 속성의 반복, 선택자 목록, 중첩, `!important`, 접두사가 있는 선언과 at-rule은 거부한다. Lightning CSS의 AST에서 블록 Flex, `row`와 `column`, 음수가 아닌 유한한 px 길이와 `flex-grow` 숫자만 허용한다. 길이는 단위 없는 0과 이미 px로 계산된 식을 포함한다. 버전 1의 필드 이름과 각 변의 순서는 [기준 JSON](styles.json)에 있다.
- 변환기는 사용한 속성만 기록한다. 예제 소비자가 화면을 계산하려면 `.screen`과 `.card`에 각각 `display:flex`가 필요하다. 계산식 원문과 선택자 우선순위는 JSON에 남지 않는다.
- 표준 오류에서 `[구문]`은 파서 예외, `[AST]`는 변환할 수 없는 규칙이나 값이다. `Warning:`에는 변환기가 돌려준 경고가 각각 한 줄씩 담긴다. `[경로]`, `[입력]`, `[출력]`은 파일 처리 단계다. 성공하면 종료 코드는 0이고 오류가 있으면 1이다. 호출자는 성공한 실행의 출력만 읽는다.
- 출력은 실험 전용 일반 파일로 지정한다. 변환 전에 기존 출력을 지우며, 임시 파일을 완전히 쓴 뒤 같은 파일시스템에서 최종 이름으로 하드 링크를 만든다. 이때 이름이 이미 생겼으면 실패한다. 입력과 같은 파일, 심볼릭 링크나 여러 이름이 있는 기존 출력은 거부한다. 강제 종료 시 임시 디렉터리가 남을 수 있다. 같은 출력에 대한 동시 실행이나 전원 장애 후 복구를 보장하지 않는다.
