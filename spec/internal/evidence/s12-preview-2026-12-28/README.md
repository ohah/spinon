# S12 · 실행 중 오류와 저장 복구

[사전 기준](../../../../plan/s12-preview-diagnostics.md) · [CLI 0.1.0-draft](../../../api/cli.md) · [구현](../../../../packages/cli/src/runtime.mjs)

2026-12-28 KST, [S13의 환경](../s13-developer-cli-2026-12-27/README.md)에서 Chrome 159, Android API 37 ARM64 에뮬레이터, iPhone 17 Pro iOS 26.2 시뮬레이터로 각각 개발 세션을 열었다. 웹에서 버튼을 클릭하고 Android는 adb, iOS는 idb로 좌표를 눌렀다. [웹](web.json)·[Android](android.json)·[iOS](ios.json)는 각 세션의 logs --limit 100 --json 결과다. `node verify.mjs`로 세 파일을 검사한다.

첫 App.jsx는 다음과 같다.

```jsx
import { useState } from 'react';
export default function App() {
  const [value] = useState(21);
  console.info('private-message', {toString(){throw Error('secret')}});
  function handle() {
    console.warn('private-message');
    throw new Error('private-exception');
  }
  return <button onClick={handle}>{value}</button>;
}
```

| 세대 | 입력 | 결과 |
| --- | --- | --- |
| 1 | 첫 렌더 후 탭 | 21, info 인수 2개, warn 1개, 예외 7행 11열, inspect 종료 8 |
| 2 | 맨 위에서 console.debug 한 줄 뒤 `throw new Error('private-exception');` | 예외 2행 7열, inspect 종료 8 |
| 3 | 생성 예제의 초기값을 8, 증가량을 4로 바꿔 저장하고 탭 | 8 → 12 |
| 3 유지 | `export default function App(){return <button>;}` | 빌드 실패 1행 46열, 기존 화면 12 유지 |
| 4 | 올바른 예제에 `import './dep.js';` 추가, dep.js 첫 줄에 `console.log('private-value');` | 8, dep.js 1행 9열 |
| 5 | dep.js 맨 위 빈 줄 두 개 추가 후 다시 탭 | JS 해시는 같고 소스맵이 바뀌어 3행 9열, 8 → 12 |

[기본 검사와 CLI·MCP 대조 9건](tests.txt)은 5세대에서 실행했다. [바이너리 검사](binaries.txt)는 APK의 libcounter.so 및 Counter.app/Counter에서 세 문자열을 찾았다. 개발용에만 나타났다. 비개발 비교군도 S05 시험 앱을 포함하며 스토어용 바이너리나 실기기 검증은 아니다. 웹의 라이브러리 내부 호출은 위치가 비어 있을 수 있다. 콘솔 출력 전체, Inspector, 상태 보존 교체는 검사하지 않았다.
