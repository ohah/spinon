# 앱 화면 상태

2026-12-28 · 0.1.0-draft · 비공개 문서 앱 · [타입](../../packages/platform/src/index.d.mts) · [예제](../../packages/cli/examples/platform/App.jsx) · [비교 근거](../internal/evidence/j14-platform-2026-12-28/README.md)

모바일 문서 앱의 spinon.json에 `"platformEvents": true`를 넣고 앱을 다시 빌드한다. 호스트가 현재 상태를 등록하고 앱 코드는 @spinon/platform에서 마지막 상태를 읽는다. 웹에서는 별도 설정 없이 문서 가시성을 사용한다.

```jsx
import { useSyncExternalStore } from 'react';
import { getPlatformState, subscribePlatformState } from '@spinon/platform';

export default function Screen() {
  const info = useSyncExternalStore(subscribePlatformState, getPlatformState);
  return <p>{info.active ? '활성' : '정지'}</p>;
}
```

## 읽기와 구독

- getPlatformState()는 읽기 전용 객체를 동기 반환한다. 값이 바뀌지 않으면 같은 참조를 반환한다. platform은 web, android, ios 중 하나다.
- subscribePlatformState(run)은 변경될 때마다 새 상태를 넘긴다. 등록 시 즉시 호출하지 않는다. 반환 함수를 호출하면 해당 등록만 해제하며 반복 호출은 무시한다. 전달 중 해제된 구독은 건너뛴다. 한 구독에서 발생한 예외는 다른 구독에 전달을 마치고 마이크로태스크에서 보고한다. 활성·비활성 알림은 앱 종료 시 데이터 저장을 보장하지 않는다.
- 모바일은 UI에서 상태를 읽고 렌더 큐에서 세션에 전달한다. JS 실행 스레드의 첫 앱 실행 전에 형식 1의 현재 값을 설치한다. 앱은 OS 객체와 V8 포인터를 받지 않는다. 같은 앱의 JS가 읽고 변경할 수 있는 값이므로 인증과 권한 판정에는 쓰지 않는다.

|값|Chrome|Android|iOS|
|---|---|---|---|
|active|[문서가 보이는지](https://developer.mozilla.org/en-US/docs/Web/API/Document/visibilitychange_event)|Activity의 onResume과 onPause|UIApplication 활성과 비활성|
|safeArea|알 수 없어 null|[시스템 바와 컷아웃](https://developer.android.com/reference/android/view/WindowInsets)의 여백을 배율로 나눈 값|[창의 안전 영역](https://developer.apple.com/documentation/uikit/uiview/safeareainsets)|
|keyboardHeight|알 수 없어 null|[표시된 IME의 하단 여백](https://developer.android.com/develop/ui/views/layout/sw-keyboard)을 배율로 나눈 값|[마지막 키보드 프레임](https://developer.apple.com/documentation/uikit/uiresponder/keyboardframeenduserinfokey)과 창의 아래쪽이 겹치는 높이|

모바일은 논리 픽셀 단위로 소수점 셋째 자리까지 전달한다. safeArea는 top, right, bottom, left를 가진다. 앱의 네이티브 표면이 이미 이 여백을 제외한다. 창 아래쪽의 키보드 높이는 안전 영역과 겹칠 수 있다. 화면을 가리지 않으면 0이다. iOS에서는 창 너비를 채우고 하단에 붙은 키보드만 센다. 하드웨어 키보드 연결 여부, 입력 언어와 IME 조합 문자열을 알려 주지 않는다.

## 오류와 한계

- 문서 앱이 아니거나 불리언 이외의 설정을 보내면 PROJECT다. 설정을 생략하거나 false로 빌드한 모바일 앱, 형식이 다른 호스트의 읽기와 구독은 Error를 던진다. 잘못된 콜백은 TypeError다. 이 기능을 켠 프로젝트는 추가 호스트 기능을 받지 않는 사전 빌드 미리보기와 서명 OTA 미리보기에서 사용할 수 없다.
- 구독자가 화면을 바꾸면 새 문서와 직전 화면의 시점이 달라질 수 있다. 컨트롤 조회 결과가 유효하지 않으면 새 문서를 표시할 수 있을 때 한 번만 다시 읽는다. 정상적인 빈 배열은 편집기를 제거한다. 여전히 읽을 수 없으면 기존 컨트롤을 비활성화하거나 제거한다.
- React 문서 앱에서 웹·모바일 입력을 대조했다. Vue와 Svelte는 모듈을 포함하는 빌드를 확인했다. 멀티 윈도, 분리 키보드, 실기기 및 공개 지원 판정은 남아 있다. [시스템 뒤로 가기](router.md#android-시스템-뒤로-가기)와 [외부 링크](router.md#외부-링크)는 각각의 설정을 사용한다.

## 선택 촉각과 카메라 권한

문서 앱의 spinon.json에 필요한 항목만 적고 다시 빌드한다. 화면 상태 구독과 독립적으로 선택할 수 있다. 두 옵션을 모두 생략할 때는 platformActions 자체를 생략한다.

```json
{
  "schemaVersion": 1,
  "entry": "App.jsx",
  "renderer": "document",
  "platformActions": {
    "selection": true,
    "cameraReason": "프로필 사진을 찍을 때 카메라를 사용합니다."
  }
}
```

```jsx
import {useEffect, useState} from 'react';
import {platformButton, subscribePlatformAction} from '@spinon/platform';

export default function Request() {
  const [label,setLabel] = useState('카메라 사용 전');
  useEffect(() => subscribePlatformAction(({action,status}) => {
    if (action === 'camera') setLabel(status);
  }), []);
  return <div>
    <p>{label}</p>
    <button {...platformButton('selection')}>선택 진동</button>
    <button {...platformButton('camera')}>카메라 권한</button>
  </div>;
}
```

- selection은 true만 받는다. cameraReason은 앞뒤 공백과 제어 문자, 줄바꿈이 없는 비어 있지 않은 UTF-8 설명으로 최대 256바이트다. 카메라를 선언한 앱만 Android CAMERA 권한과 선택적 카메라 기능, iOS NSCameraUsageDescription을 포함한다. 잘못된 키나 값은 PROJECT다. 이 기능을 추가한 앱은 사전 빌드 미리보기와 서명 OTA 미리보기에서 거절한다.
- platformButton은 id와 onClick을 반환한다. 문서에서 각 버튼은 하나씩만 사용하고 id를 덮어쓰지 않는다. 모바일은 현재 표시한 장면에서 누른 button의 id가 spinon-haptic-selection 또는 spinon-camera-permission이고 해당 기능이 설정된 경우에만 호스트 작업으로 처리한다. 이때 일반 클릭은 따로 전달하지 않는다. disabled 또는 뒤로 가기 버튼과 함께 사용하지 않는다. 조사 모드에서는 조사만 한다.
- Chrome, 미설정 모바일 기능, JS에서 직접 호출한 onClick은 모두 unavailable을 전달한다. 잘못된 작업 이름과 콜백은 TypeError다. subscribePlatformAction은 결과마다 읽기 전용 객체를 보내며 반환 함수로 등록마다 해제한다. 마지막 결과를 저장하거나 재생하지 않는다. JS에서 결과를 모방할 수 있으므로 접근 권한의 증거로 사용할 수 없다.
- selection은 Android CLOCK_TICK 요청을 뷰가 받았거나 iOS selectionChanged를 호출하면 requested, 거절되면 unavailable이다. 실제 진동 발생 여부는 기기와 사용자 설정에 달려 있다.
- camera는 카메라 권한만 요청한다. 상태는 granted, denied, restricted(iOS 제한) 또는 unavailable이다. 이미 허용한 권한은 다시 묻지 않는다. Android는 OS에 재요청을 맡기며 결과가 비었으면 unavailable이다. iOS는 미결정 상태에서만 묻는다. 카메라 장치가 없는 환경에서 권한과 장치 사용 가능 여부는 다를 수 있다. 촬영, 파일 저장, 설정 화면 열기는 제공하지 않는다.
- 창이 활성화된 동안 사용자가 누른 경우에만 요청하며 진행 중인 중복 권한 요청은 무시한다. OS 응답이 비활성 상태에서 도착하면 같은 화면 호스트가 복귀할 때 보낸다. 화면이 사라지거나 프로세스가 종료되면 콜백을 보장하지 않는다. [재현 앱](../../packages/cli/scripts/actions-input.jsx)과 [OS 입력 검사](../internal/evidence/j14-actions-2026-12-28/README.md)를 참조한다.
