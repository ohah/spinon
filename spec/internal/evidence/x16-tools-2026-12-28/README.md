# SC-HTML-001 검사기 원본

[React 결과](../x16-html-matrix-2026-12-28/README.md)는 582c5a0ee의 [화면 검사기](582c5a0ee-check-record.mjs.txt)와 [입력 도구](582c5a0ee-record-host.mjs.txt)를 사용했다. [Vue·Svelte 결과](../x16-frameworks-2026-12-28/README.md)는 같은 입력 도구, d72b0c664의 [화면 검사기](d72b0c664-check-record.mjs.txt)와 [컴파일러 연결 코드](d72b0c664-frameworks.mjs.txt)를 사용했다. 각 파일은 git show로 추출한 원문이다.

[재검사](../../../../packages/cli/scripts/html-results.mjs)는 보존한 matrix.json의 정확한 SHA-256을 식별해 해당 도구의 원문만 참조한다. 새 기록이나 다른 종합 파일에는 현재 코드를 사용한다. 원문에서 코드를 실행하지 않는다. 각 예제·이미지·렌더러 입력과 결과 파일은 계속 개별 대조한다. [이전 비교](../../../../plan/x07-frameworks.md) 중 공용 입력 도구 수정 후 해시 차이를 발견했다. 보존한 두 묶음의 60단계를 다시 검사하고 React의 [7가지 잘못된 기록](../x16-html-matrix-2026-12-28/reject.py)도 거부했다.

[X03](../x03-frameworks-2026-12-28/README.md)과 [J18](../j18-frameworks-2026-12-28/README.md)의 Rspack 기록에는 [55c212034의 번들러](55c212034-rspack.mjs.txt)를 연결한다. 두 작업의 Vue·Svelte 입력은 [b85e6c684의 컴파일러 연결 코드](b85e6c684-frameworks.mjs.txt)와 일치한다. [하위 진단 작업](../../../../plan/x07-nested.md) 직전에 X03 재검사에서 Rspack 입력의 차이를 재현했다. 세 종합 파일은 전체 해시와 번들러가 정확히 일치할 때만 위 원문을 참조한다. J18은 이 검사에 더해 현재 컴파일러로 18개 앱의 JS·맵과 HTML 54개를 다시 대조한다.
