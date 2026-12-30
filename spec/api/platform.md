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

[문서 앱의 회전](../internal/0135-document-rotation.md)에서 기기 배율과 여백을 사용해 제출 상자와 OS 좌표를 비교한다. CSS 미디어 규칙의 기준은 안전 영역 안의 뷰포트다.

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
- 창이 활성화된 동안 사용자가 누른 경우에만 요청하며 진행 중인 중복 권한 요청은 무시한다. OS 응답이 비활성 상태에서 도착하면 같은 화면 호스트가 복귀할 때 보낸다. Android는 [현재 표면의 연결](../internal/0135-document-rotation.md#android의-표면-연결-응답)에 성공할 때까지 보류한다. 화면이 사라지거나 프로세스가 종료되면 콜백을 보장하지 않는다. [재현 앱](../../packages/cli/scripts/actions-input.jsx)과 [OS 입력 검사](../internal/evidence/j14-actions-2026-12-28/README.md)를 참조한다.

## 사용자가 선택한 파일

2026-12-28 · 0.1.0-draft · [React 19 예제](../../packages/cli/scripts/picker-input.jsx) · [입력과 비교](../internal/evidence/j07-picker-2026-12-28/README.md)

문서 앱의 spinon.json에 `"platformActions": {"file": true}`를 추가하고 다시 빌드한다. 다른 작업을 함께 쓸 때는 같은 platformActions에 키를 추가한다. React에서는 다음과 같이 구독한다.

```jsx
import { useEffect, useState } from 'react';
import { fileButton, fileInput, subscribePickedFile } from '@spinon/platform';

export default function Attachment() {
  const [message, setMessage] = useState('첨부할 파일을 고르세요');
  useEffect(() => subscribePickedFile(({status, file}) => {
    setMessage(file ? file.name + ' ' + file.size : status);
  }), []);
  return <div>
    <p>{message}</p>
    {typeof window === 'undefined'
      ? <button {...fileButton()}>파일 선택</button>
      : <input {...fileInput()} />}
  </div>;
}
```

- 웹의 fileInput()은 단일 파일 입력의 속성, change 처리기와 React 19의 ref 콜백을 반환한다. ref는 cancel을 직접 구독하고 해제한다. 파일을 읽기 전에 입력값을 비워 같은 항목을 다시 고를 수 있다. 웹의 파일 입력은 브라우저가 제공하므로 별도의 모바일 설정이 필요 없다.
- 모바일 fileButton()은 예약 ID spinon-file-picker와 클릭 처리기를 반환한다. 설정을 켜고 실제 버튼 입력이 발생하면 Android는 ACTION_GET_CONTENT, iOS는 UIDocumentPickerViewController를 연다. 설정을 끈 버튼과 JS에서 클릭 처리기만 호출한 경우에는 unavailable을 보낸다. 파일 경로를 입력받는 함수는 없다. 진행 중인 모바일 중복 요청은 무시한다.
- subscribePickedFile(run)은 결과가 도착한 시점에 등록된 모든 구독자에게 동결한 결과 객체를 전달한다. 앱 전체에서 공유하므로 파일이 필요한 화면에서 구독하고 해제한다. 반환 함수는 한 등록만 해제한다. 잘못된 콜백은 TypeError다. JS 호출자가 결과를 꾸밀 수 있으므로 사용자 인증 근거로 쓰지 않는다.
- selected 결과의 file은 읽기 전용 바이트를 복사한 File이다. MIME은 application/octet-stream, lastModified는 0이다. 표시 이름이 비었거나 255 UTF-16 단위를 넘거나 경로 구분자, 제어 문자, 점 한 개 또는 두 개를 담은 경로 구성 요소이면 file.bin을 사용한다. 파일 이름과 확장자는 신뢰할 수 없는 입력이다.
- 다른 결과의 file은 null이다. 사용자가 창을 닫으면 cancelled, 262,144바이트를 초과하면 too-large, 제공자가 형식을 지원하지 않거나 읽기가 실패하면 unavailable이다. Android에서 같은 화면 호스트가 살아 있고 표면 연결이 끝나지 않았다면 [다음 정상 연결](../internal/0135-document-rotation.md#android의-표면-연결-응답)과 활성 상태를 기다린다. 결과를 재전송하거나 자동으로 업로드하지 않는다. 앱이 [폼과 요청](js-session.md#바이너리와-읽기-스트림)을 별도로 만들 수 있다.
- Android는 단일 content URI를 읽고 iOS는 선택한 일반 파일을 읽는 동안만 접근 범위를 연다. 모바일은 백그라운드에서 한도보다 한 바이트 더 읽어 검사하고 파일을 닫는다. 경로·핸들·지속 권한을 JS에 주지 않는다. OS나 제공자의 임시 저장 용량, 응답 시간과 세션 전체 메모리에는 이 상한이 적용되지 않는다. 제공자 응답이 멈추거나 화면 호스트가 사라지면 결과를 보장하지 않는다. 사전 빌드 미리보기와 OTA 미리보기에는 이 작업을 추가할 수 없다.

## 웹 터치 중 버튼 교체

0.1.0-draft · [타입](../../packages/platform/src/touch.d.mts) · [직접 비교](../internal/evidence/s08-web-touch-2026-12-28/README.md)

Chrome 159에서는 누른 버튼이 사라지면 손을 뗄 때 같은 자리에 있는 다른 버튼을 실행할 수 있다. Spinon CLI의 웹 문서 앱은 이 재지정을 기본으로 차단한다. React, Vue와 Svelte의 [출력과 실제 접촉](../internal/evidence/s08-button-taps-2026-12-29/README.md)을 Vite와 Rspack에서 확인했다. 앱 코드보다 먼저 시작 모듈이 한 번 등록하며 개발 중 컴포넌트를 교체해도 유지된다.

spinon.json의 webButtonTaps 값은 same-button이 기본이다. 브라우저 동작이 필요하면 browser로 지정한다. 이때 앱이 다음 함수로 보호할 구간을 직접 정할 수 있다. 마지막 등록을 해제하면 브라우저 동작으로 돌아간다. same-button에서는 앱이 추가한 등록을 모두 해제해도 시작 모듈의 등록은 남는다.

```js
import {guardButtonTaps} from '@spinon/platform/touch';
const release = guardButtonTaps();
// 앱 종료 시
release();
```

- 주 포인터의 신뢰된 touch 입력이 #app 안에서 시작하면 가장 가까운 button 또는 a를 약한 참조로 보관한다. 같은 번호의 첫 click이 #app의 버튼이나 링크에 도착하면 처음 누른 요소와 같은 객체일 때만 허용한다. 그 안에서 자손만 교체하면 같은 대상으로 본다. 같은 요소에서 핸들러만 교체하는 경우는 구별하지 않는다.
- [링크](../internal/evidence/s08-link-tap-2026-12-31/README.md)는 터치 시작과 클릭 캡처 시점에 href 속성의 유무와 문자열, 브라우저가 해석한 주소도 같아야 한다. 예를 들어 같은 a에서 #one을 #two로 바꾸면 해당 터치로는 처리기가 실행되지 않고 주소도 이동하지 않는다. 새로 탭하면 #two로 이동할 수 있다. 두 관찰 사이에만 바뀌었다가 복원된 값, target·download 속성과 클릭 처리기 안의 변경은 이 비교에 포함하지 않는다.
- 주 접촉을 취소하거나 첫 click을 처리하면 요소와 주소를 지우고 포인터 번호만 남긴다. 다른 손가락이 닿으면 주 접촉과 추가 접촉의 번호를 함께 기록한다. 이 번호로 뒤늦게 #app의 버튼이나 링크에 도착한 터치 클릭과 다른 버튼이나 링크로 재지정된 터치 클릭은 window 캡처 단계에서 기본 동작과 이후 전파를 취소한다.
- 다음 주 접촉이 시작되거나 창이 포커스를 잃거나 페이지를 떠나거나 마지막 등록을 해제하면 번호까지 지운다. 새 주 접촉은 같은 번호를 재사용할 수 있다. 앱 밖의 버튼과 링크, 마우스·키보드·펜·스크립트 클릭과 이 접촉에서 관찰하지 않은 포인터 번호는 가로채지 않는다. 설치 전에 실행된 리스너의 동작은 되돌리지 않는다.
- 사용자별 해제 함수는 반복 호출할 수 있다. 문서 앱은 호스트가 만든 #app을 유지한다. 직접 루트를 교체하려면 browser 모드에서 등록을 모두 해제하고 새 #app에서 다시 설치한다. window·PointerEvent·WeakRef나 앱 루트가 없으면 등록 없이 빈 해제 함수를 반환한다. 모바일 문서 앱은 OS 입력 경로의 [탭 시작점과 화면 순번](../internal/0144-button-click.md#터치-중-교체)을 사용한다.
- 모바일은 표시 결과가 바뀌면 같은 버튼이어도 실행을 보류할 수 있다. 웹은 위의 요소와 주소 비교를 사용한다. 포인터 정보를 제공하지 않는 브라우저, iframe, Shadow DOM과 물리 기기에서의 지원은 미정이다.
