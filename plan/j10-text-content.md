# J10 · 한 번에 바꾸는 textContent

2026-12-28 · 0.1.0-draft · [WHATWG DOM](https://dom.spec.whatwg.org/#dom-node-textcontent) · [기존 문서](../spec/internal/0020-s03-dom-facade.md)

- Node 24.20.0·React 19.2.8 프로덕션 앱을 Vite 8.3.1·Rspack 2.2.7로 만든다. Chrome 159의 빈 페이지에서 먼저 결과를 기록하고 웹·Android 17 ARM64 AVD·iPhone 17 Pro iOS 26.2 Simulator 앱의 버튼을 두 번 눌러 같은 함수가 반환한 모든 행의 값과 순서를 비교한다.
- 혼합 자식의 하위 트리 보존과 분리, 보관한 목록, 동일 값 대입 뒤 새 Text, 공백·빈 값·한글·이모지·짝 없는 surrogate, 숫자·객체·예외와 문자열 변환 중 재진입을 검사한다. Document의 대입은 인수 변환 뒤 효과가 없어야 한다. Chrome에서 textContent와 nodeValue의 null·undefined는 빈 문자열이지만 Text.data의 undefined는 문자열이다.
- 모바일에서는 C++ 경계의 묶음 최대 256개와 UTF-16 1,048,576단위, 이름 1,024단위, 대기 ID 256개를 별도 검사한다. 여러 번의 과대 입력 뒤에도 다음 정상 생성과 교체는 성공해야 한다. 255개 자식을 비우는 동작은 가능하나 새 Text까지 넣으면 257개 작업이므로 원본을 유지하고 QuotaExceededError를 반환해야 한다. 254개와 새 Text는 허용한다. JS 모의 호스트에서 커밋 거부와 단일 묶음을 별도 검증한다.
- 모든 값 변환 뒤의 상태에 한 번만 커밋하며 이전 자식을 미리 지우지 않는다. 기존 생성 경로도 C++ 파싱 실패 전 ID를 예약하는지 재현한다. 실패로 대기 ID가 고갈되면 함께 수정한다. 자동 수집 시점, 프레임워크 소유권 우회, CSS 갱신 및 실기기 성능은 범위 밖이다.
