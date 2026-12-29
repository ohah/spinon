# U06 · 읽기 전용 입력의 선택과 다시 편집하기

2026-12-30 KST · 0.1.0-draft · [계획](../../../../plan/u06-readonly.md) · [입력 계약](../../0109-document-controls.md#읽기-전용-입력) · [비교 앱](../../../../packages/cli/scripts/readonly/App.jsx)

## 일반 빌드

354fd879e의 모바일 렌더러에 같은 React 입력 테스트를 넣으면 [속성 오류](before.log)로 중단된다. 변경 후 [React·Vue·Svelte의 렌더러 검사](renderer.log)와 별도로 React 앱을 Vite와 Rspack으로 빌드했다. 웹은 Headless Chrome 159의 실제 DOM을 기준으로 삼았다. Android 17 API 37 ARM64 AVD와 iOS 26.2 ARM64 Simulator는 앱이 표시한 상태와 OS 접근성 트리의 Code 값을 따로 읽었다.

| Next 횟수 | 입력란 상태 | 동작 | 화면 값 | 누적 변경 |
| --- | --- | --- | --- | --- |
| 0 | 읽기 전용 | 7과 3 입력 시도 | A💙한 | 0 |
| 1 | 읽기 전용 | 앱이 B로 변경한 뒤 입력 시도 | B | 0 |
| 2 | false | 7과 3 입력 | B73 | 2 |
| 3 | 다시 읽기 전용 | 입력 시도 | B73 | 2 |
| 4 | disabled와 읽기 전용 | 비활성 확인 | B73 | 2 |
| 5 | 두 제한 해제, readOnly 생략 | 7과 3 입력 | B7373 | 4 |

여섯 조합의 단계별 화면과 전후 상태는 web·android·ios 뒤에 -vite 또는 -rspack을 붙인 폴더에 있다. 웹에서는 같은 DOM 노드와 속성의 유무, 포커스와 선택을 함께 확인했다. 모바일 일반 빌드에서는 입력란을 누르고 OS 경로로 글자를 보냈다. 모바일에서 선택과 조합 범위를 직접 읽은 것은 아래 검증 사본이다.

## 편집기 구동 사본

Vite로 만든 editor-android와 editor-ios의 각 열 단계에서 같은 편집기와 처음·나중 관찰값을 확인했다. UTF-16 구간 [1, 3]의 이모지를 선택한 뒤 Android의 접근성 텍스트 교체 요청은 거부됐다. iOS는 복사를 허용하고 잘라내기를 금지했으며 삽입·삭제·교체·조합 요청 뒤에도 선택과 원문이 남았다. 시스템 메뉴의 실제 실행과 클립보드 내용은 측정하지 않았다.

잠금을 풀고 B 다음에 한을 조합하면 B한과 조합 범위 [1, 2]가 보였다. 다시 잠근 뒤 조합 표시는 사라졌다. Android에서는 화면 키보드가 끼어들지 않도록 포커스를 두지 않고 편집기가 발급한 InputConnection으로 조합했다. 잠그기 전의 연결로 끝을 보내도 B한, 변경 1회, 리비전 5였다. iOS에서는 포커스가 있는 상태로 조합하고 Next를 누른 뒤 포커스가 사라졌다. 조합 종료와 포커스 이탈의 선후는 분리할 수 없다. 그 뒤 조합과 삽입을 다시 시도해도 같은 결과였다. 두 플랫폼 모두 제한을 해제하고 새 입력을 보내면 B한!, 변경 2회, 리비전 8이었다. 실기기 키보드와 보조 기술의 발화는 미검증이다.

같은 변경으로 기존 조합 앱도 새로 빌드했다. composition에 편집기 구동 30단계와 일반 앱 16단계를 보관한다. 과거 선택·조합 앱의 보관 기록은 별도 경로와 당시 호스트의 지문으로 검증한다.

## 재현과 판정

저장소 루트에서 다음 명령으로 [검사 결과](replay.log)를 재현한다. 일반 단계의 값·활성·횟수를 바꾼 30건과 구동 기록의 필수 필드를 지운 180건을 거부해야 한다.

```sh
d=spec/internal/evidence/u06-readonly-2026-12-30
node packages/cli/scripts/readonly/verify.mjs "$d"
node packages/cli/scripts/composition/verify.mjs "$d/composition" --current
node --test --test-name-pattern='읽기 전용' packages/react/test/document.test.mjs packages/vue/test/document.test.mjs packages/svelte/test/document.test.mjs
```

다시 수집할 때는 빈 작업 경로와 전용 가상 기기를 사용한다. 일반 앱은 `node packages/cli/scripts/readonly/run.mjs 작업경로 기록경로 번들러 플랫폼 기기ID 소켓`으로 빌드하고 실행한다. 웹은 마지막 두 인자를 생략한다. 모바일 구동 사본은 composition/fixture.mjs의 fixture에 플랫폼과 원본 호스트 문자열, `readonly`를 전달해 별도 사본의 호스트를 text로 바꾸고 그 루트의 ime-플랫폼.json에 hashes를 쓴다. composition/build.mjs에는 빌드경로·사본경로·vite·플랫폼·readonly를, composition/collect.mjs에는 빌드경로·기록경로·기기ID·소켓·readonly를 전달한다. 기존 조합 회귀는 같은 절차에서 기존 앱과 구동 코드를 쓴다.

처음에는 Android DEX만으로 빌드를 구별하려 했으나 두 일반 APK에서 같은 편집기 코드가 나왔다. [수집기](../../../../packages/cli/scripts/readonly/payload.mjs)에 새 출력 파일 경로와 일반 Android Vite·Rspack, 일반 iOS Vite·Rspack, 사본 Android·iOS 순서로 여섯 out 경로를 넘겼다. 각 라이브러리 또는 실행 파일에서 app.js와 shell.html 원문이 한 번씩 들어 있는지, 편집기 코드에 검증 표식이 사본에서만 보이는지 검사했다. [결과](payload.json)에서 Android의 두 번들러는 libcounter.so가 다르고 같은 Vite의 두 사본은 DEX가 다르다. iOS에서는 실행 파일로 두 역할을 확인했다. 기록 재검사는 수집한 지문과 앱 파일 목록을 대조한다. 실행 파일 자체는 저장소에 포함하지 않는다.
