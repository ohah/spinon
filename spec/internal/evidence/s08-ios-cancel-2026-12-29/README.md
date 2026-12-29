# S08 · iOS에서 길게 누른 뒤 취소와 정상 탭을 대조

2026-12-29 · 0.1.0-draft · [사전 기준](../../../../plan/s08-ios-cancel.md) · [버튼 전송](../../0144-button-click.md) · [기존 교체 시험](../s08-replaced-frame-2026-12-29/README.md)

## 언제 취소됐는가

iPhone 17 Pro iOS 26.2 Simulator의 전용 세트와 idb를 사용했다. macOS ARM64, Node 24.20.0, React 19.2.8과 [Vite 8.3.1](vite/run.json), [Rspack 2.2.7](rspack/run.json)으로 새 앱을 만들었다. [시험용 뷰](../../../../packages/cli/scripts/burst/cancel/Touch.mm)는 일반 뷰와 같은 제약으로 창에 연결하고 기존 터치 메서드를 호출한다. 버튼 중앙을 0.45초 누르는 입력에서 0.12초로 설정한 인식기가 시작되고 UIKit이 뷰에 취소를 전달했다. 이후 시험 코드가 이미 취소한 접촉의 탭 종료를 두 번 더 전달했다. 다음 정상 탭에서는 UIKit이 전달한 인식기로 종료를 한 번 더 처리했다.

| 단계 | 누적 종료 시도 | 누적 거부 | 버튼 선택 | 처음·교체 호출 | 최종 제출 순번 |
|---|---:|---:|---:|---|---:|
| 시작 | 0 | 0 | 0 | 0·0 | 1 |
| 취소와 늦은 종료 두 번 | 2 | 2 | 0 | 0·0 | 1 |
| 정상 탭과 중복 종료 | 4 | 3 | 1 | 1·0 | 3 |
| 교체 뒤 새 탭 | 5 | 3 | 2 | 1·1 | 4 |
| 핸들러 제거 뒤 새 탭 | 6 | 3 | 3 | 1·1 | 5 |

두 번들러의 관찰 결과가 같았다. 초기 장면에서 [취소 뒤](vite/cancel.png)까지 선택과 추가 제출은 모두 0회였다. 정상 탭으로 첫 핸들러가 실행되면 타이머가 버튼을 교체해 두 번 제출한다. [새 탭](rspack/fresh.png)으로 교체한 버튼이 실행된 뒤에는 [같은 버튼을 선택](rspack/removed.png)해도 핸들러는 실행되지 않는다. 같은 프로세스의 입력 통계, 접근성 이름과 JS 호출 수, 명령 통계, 장면과 선택 내역을 함께 대조했다. 취소와 중복 종료 기록 누락, 다른 프로세스와 장면, 눌리지 않은 버튼 활성화 등 각 17가지 변조를 거부했다.

## 시험 코드 분리

기본 문서, 프레임 기록을 켠 개발 문서, 취소 시험 앱에 각각 빈 렌더러와 셸을 사용해 별도 링크하고 서명을 검사했다. 처음에 기본 문서용 라이브러리를 개발 앱에 잘못 연결해 조사와 스타일 교체, 선택 기록 함수가 없다는 오류가 났다. Cargo 기능 목록을 확인하고 개발용 cli-document-preview와 기본 c04-runtime-gpu 정적 라이브러리를 나눠 재실행했다. [실행 파일 비교](isolation.json)에서 세 파일 모두 SpinonView가 있고 시험 앱에만 취소용 클래스 세 개와 기록 경로가 포함됐다. 기본 문서 모드에서 시험 앱을 강제로 지정한 빌드는 종료 코드 1로 거부됐다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/burst/pressure.mjs "$out/$bundler" "$sim" "$bundler" cancel "$IDB_SOCKET"
done
node packages/cli/scripts/burst/cancel/verify.mjs spec/internal/evidence/s08-ios-cancel-2026-12-29
```

SPINON_SIM_DEVICE_SET은 전용 Simulator 세트를 가리켜야 한다. 앞 명령은 새 앱의 입력을 수집한다. 마지막 명령은 저장한 두 앱의 10단계와 [실행 파일 검사기](../../../../packages/cli/scripts/burst/cancel/verify.mjs)로 기록한 요약을 대조한다. 저장소에는 서명된 실행 파일을 넣지 않는다. 실제 장치, 다른 입력의 대기가 겹친 경우와 OS가 중복 종료를 발생시키는 빈도는 측정하지 않았다.
