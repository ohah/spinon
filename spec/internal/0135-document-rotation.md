# 0135 · 문서 앱의 회전과 복귀

2026-12-28 · 0.1.0-draft · 비공개 문서 앱 · [계획](../../plan/s11-document-rotation.md) · [실행 기록](evidence/s11-document-rotation-2026-12-28/README.md)

## 뷰포트와 입력

[카운터](../../packages/cli/scripts/rotation/app/App.jsx)는 [플랫폼 상태](../api/platform.md)를 읽고 [버튼 크기](../../packages/cli/scripts/rotation/app/App.css)를 CSS로 정한다. 앱 구성은 아래와 같다.

```json
{"schemaVersion":1,"entry":"App.jsx","renderer":"document","platformEvents":true}
```

- Android의 SurfaceView와 iOS의 SpinonView는 이미 안전 영역 안에 있다. 여백은 앱에 알리되 CSS에서 한 번 더 빼지 않는다. 루트에서 추가 확대를 설정하지 않은 이 예제에서 물리 너비를 배율로 나눈 값이 CSS 뷰포트다. 너비가 600 CSS px 이상이면 버튼 높이는 56px, 미만이면 48px다. OS가 보고한 버튼 중심을 화면에서 구할 때만 안전 영역의 원점 이동을 더한다.
- [제출 장면](0113-document-inspect.md)의 bounds는 물리 픽셀이다. Android의 UI 트리 좌표는 물리 픽셀이고 iOS의 XCTest 좌표는 포인트다. 웹은 브라우저 창의 CSS 픽셀을 쓴다. 플랫폼 모듈에서 웹의 여백은 null이다. 미디어 규칙 자체에 platformEvents 설정은 필요하지 않다.
- CSS 뷰포트가 변하면 같은 스크립트와 문서에서 스타일과 배치를 다시 계산한다. 플랫폼 상태 구독자가 여백이나 활성 상태를 그리면 문서 revision도 변할 수 있다. JS 모듈을 다시 실행하거나 버튼을 다시 만들지 않는다. 앱 프로세스 종료나 개발 세션의 전체 교체에는 이 보존 조건이 적용되지 않는다.

## 수명과 실패

- [Android](../../packages/cli/native/SpinonActivity.java)는 surfaceChanged에서 준비 상태와 이전 동작을 무효화한다. [렌더 큐](../../packages/cli/native/android.cc)가 이전 렌더러와 창 참조를 해제하고 새 표면을 연결한다. surfaceDestroyed는 해당 큐에서 분리를 마칠 때까지 반환하지 않는다. [연결 응답](#android의-표면-연결-응답)이 오기 전에는 프레임과 대기 중인 파일·권한 결과를 보류한다. onPause와 onResume에서 프레임 및 타이머를 전환한다.
- [iOS](../../packages/cli/native/ios.mm)는 첫 연결에서 UIKit 표면을 준비·생성·설정한다. 이후 크기 변경은 같은 뷰에서 resize와 환경 갱신을 사용한다. UIKit 조작은 주 스레드로 보내며 렌더 큐의 이전 레이아웃 응답이 새 레이아웃의 컨트롤을 덮지 않도록 epoch를 검사한다. 비활성 시 디스플레이 링크를 무효화하고 활성화 때 새 요청을 받는다.
- [공통 호스트](../../packages/cli/native/app.h)는 환경 갱신, 최초 스크립트 실행, 그리기 중 실패하면 성공을 반환하지 않는다. 현재 장면의 컨트롤을 읽을 수 없으면 이전 입력 대상을 그대로 활성화하지 않는다. 개발 세션의 첫 제출 실패와 [오류 보고](../api/cli.md)는 OS 표시 확인과 구분한다.
- 한 창에서의 회전과 Home 복귀를 검사했다. 백그라운드로 보내기 직전의 모든 콜백 인도, 실제 표시 시각, GPU 장치 손실, iOS 창 파괴 후 재생성, 임의 크기와 설정 변화, 보조 기술 동작은 보장하지 않는다. [SC-LIFE-001](evidence/s08-surface-2026-12-28/README.md)은 별도 고정 화면에서 이전 세대를 주입했다. 문서 앱도 [다음 제출 예약](0031-c04-runtime-css-to-gpu.md#표면-세대와-다음-제출)을 사용한다.

## Android의 표면 연결 응답

2026-12-31 · 0.1.0-draft · [실행 기록](evidence/s11-android-attach-2026-12-31/README.md) · [권한과 파일](../api/platform.md)

- [Activity](../../packages/cli/native/SpinonActivity.java)의 surfaceChanged는 먼저 프레임 요청을 중단하고 새 연결 번호를 발급한다. 같은 크기의 교체도 포함한다. 주 스레드는 렌더 큐의 연결 응답을 기다리며 멈추지 않는다. surfaceDestroyed는 진행 중인 번호를 무효화하고 렌더 큐에서 분리를 마친다.
- [렌더 큐](../../packages/cli/native/android.cc)가 창을 얻은 뒤 렌더러 생성 또는 첫 배치와 그리기에 실패하면 실패를 기록하고 렌더러와 창 참조를 정리한다. 같은 문서 호스트와 구독은 유지한다. 새 표면 요청을 받으면 다시 연결할 수 있다. 영구 장애를 자동으로 반복 재시도하지 않는다.
- 최신 연결에 성공해야 새 프레임을 요청하고 파일·권한 결과를 보낼 수 있다. 일시 정지 중이면 onResume까지 보류한다. 편집이 제어 순번을 바꾸더라도 별도 연결 번호는 그대로다. 이미 전달한 결과는 화면 교체 시 다시 보내지 않는다. 화면에서 버튼을 누를 수 있는지는 현재 장면의 컨트롤을 정상적으로 읽었는지에 따라 결정한다.
- 예를 들어 같은 호스트에서 파일 선택을 취소한 뒤 연결을 두 번 요청하고 첫 번째만 성공했다면 두 번째 요청에서 화면은 활성화되지 않는다. 다음 정상 연결에서 취소를 한 번 전달한다. 이는 Android의 화면 수명에 대한 규칙이다. 파일을 읽는 중 앱이 종료된 경우, iOS의 창 재생성이나 사용자가 실제로 본 시각까지 보장하지 않는다.
