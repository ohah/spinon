# U06 · 한 줄 텍스트 입력의 키보드 힌트

2026-12-29 · 0.1.0-draft · [기존 문서 편집기](../spec/internal/0109-document-controls.md)

## 구현 전 비교

[HTML의 inputmode](https://html.spec.whatwg.org/multipage/interaction.html#attr-inputmode)와 표준 모드 HeadlessChrome 159의 input.inputMode를 기준으로 한다. 모바일의 단일 행 text 입력에서 키보드 힌트를 바꾼다. 힌트만으로 값을 숫자로 제한하거나 주소 형식을 검증하지 않는다. 키보드 숨김, 제출과 종류별 별도 입력 컨트롤은 이번 비교에 포함하지 않는다.

- React의 inputMode와 HTML 표기의 inputmode, Vue와 Svelte의 inputmode를 비교한다. text, numeric, decimal, tel, email, url, search와 생략·제거를 확인한다. 대문자는 ASCII 소문자로 해석한다. 두 이름의 중복, 다른 태그, 비문자열과 미지원 문자열은 모바일 문서에서 명시적으로 거부한다. 기본 이름·값·유형 처리와 기존 입력 예제를 유지한다.
- macOS ARM64, Node 24.20.0, React 19.2.8, Vite 8.3.1, Rspack 2.2.7 프로덕션 앱에서 같은 제어 입력을 재사용한다. Chrome은 inputMode·value와 포커스, Android 17 API 37.1 ARM64 AVD는 시스템 편집기 입력 종류와 IME 동작 및 화면, iPhone 17 Pro iOS 26.2 Simulator는 실제 키보드 화면과 입력란의 접근성 값을 분리한다. 제한된 세션의 가상 기기만 사용하고 시스템 키보드 설정은 바꾸지 않는다.
- 같은 필드의 값에 문자와 숫자가 함께 있어도 유지하고 OS 입력으로 73을 보낸 뒤 JS와 OS가 일치해야 한다. 힌트를 제거하면 기본 키보드로 복원한다. 기존 텍스트와 선택을 비우지 않는다. 조합 표시 중에는 새 키보드로 다시 시작하지 않는다. OS·사용자 설정에 따라 소프트 키보드 모양이나 표시 자체가 달라질 수 있다. 실제 조합 도중의 전환·플랫폼별 언어 조합·실기기는 따로 판정한다.

## 이전 제스처 기록 대조

네이티브 호스트를 바꾸자 D01의 Android·iOS 소스 지문을 현재 파일과 비교한 첫 회귀 검사가 실패했다. 두 값이 변경 직전 a37992c80의 소스와 같은지 확인한다. 저장소에 보존된 해당 두 번들러의 제스처 폴더만 원래 지문으로 검사한다. 새 수집이나 다른 경로에서 이전 지문을 그대로 받아들이면 실패다. 원본 파일을 교체하지 않는다.
