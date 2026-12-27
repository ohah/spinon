# S05.2 · 한 버튼의 문서·콜백 수명

2026-12-27 KST · [사전 기준](../../../../plan/s05-react-button-host.md) · [내부 계약 0085](../../0085-react-button-host.md) · [재실행](../../../../spikes/js-compat/README.md#j02-세션-비교)

[기존 웹 대조군](../r12-js-compat-2026-12-27/web.json)은 Chrome 159의 React DOM 버튼이다. 아래 두 대상은 V8 15.6.0 (candidate), Rust 정적 라이브러리 release와 실제 RuntimeSession을 사용한다. React 19.2.8, reconciler 0.33.0, scheduler 0.27.0, Vite 8.3.1을 고정했다.

| 실행 대상 | 원본 |
| --- | --- |
| Android API 37 ARM64 AVD | [1](android-1.txt) · [2](android-2.txt) · [3](android-3.txt) |
| iPhone 17 Pro, iOS 26.2 ARM64 시뮬레이터 | [1](ios-1.txt) · [2](ios-2.txt) · [3](ios-3.txt) |
| Rust 문서 변경·회수·권한 | [46개 검사](document-tests.log) |

실행 프로그램은 앞에서 [J02](../j02-runtime-timers-2026-12-27/README.md)의 메모리 버튼을 검사하고, 새 세션에서 renderer 번들로 실제 문서를 검사한다. 모바일 원본 여섯 개의 SHA-256은 모두 `9b58fdb4748fa448496765b5bc1f860ab1e17a9067374f9c8412236afcd2d188`이다.

1. 루트 버튼 생성, 같은 버튼의 0 → 1, 다른 버튼으로 교체, 제거 때만 문서·표시 revision이 1씩 올랐다. 중간에 처리기만 네 번 바꿔 React 커밋은 총 8회였다. 첫 글자 변경에서 두 래퍼가 유지됐다.
2. 일반 DOM으로 쓴 속성·문자·제거와 직접 DOM 묶음 수정은 거부됐다. 렌더러 권한의 중복 발급도 거부됐다. Rust에서는 반대 방향의 수정·이동과 묶음 실패 후 복원, 미지 출처를 확인했다.
3. 대상을 교체한 뒤 이전 노드, 처리기 제거 상태, unmount 뒤 분리된 노드에는 처리기가 호출되지 않았다. 등록된 함수는 current → throw → again → again 순으로 실행됐다. 오류는 -4 한 번이었다.
4. 별도 세션에서 허용 길이를 넘긴 텍스트를 보냈을 때 마지막 글자 stable이 유지되고 이후 입력에서 콜백은 0회였다.
5. 중간 검사에서 unmount 뒤에도 제거 전의 5번째 커밋을 기다려 [Android](android-wait-before.txt)와 [iOS](ios-wait-before.txt) 양쪽에서 실패했다. 실제 문서와 표시 revision은 이미 4였다. 제거 뒤에는 8번째 커밋을 기다리도록 검사 코드를 수정했다.

노드 dispatch와 문서 상태를 검증한 단계다. 앱 터치·GPU 출력, presentation 확인과 JS 입력의 연결이 남아 있어 S05.2는 열어 둔다.
