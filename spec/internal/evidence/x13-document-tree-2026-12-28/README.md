# X13 문서 트리와 화면의 대조

2026-12-28 KST · [사전 판정](../../../../plan/x13-document-tree.md) · [계약](../../0113-document-inspect.md) · [검사](verify.py)

[폼](../../../../packages/cli/examples/form/App.jsx)을 임시 디렉터리 세 개로 복사해 CLI dev로 실행했다. 같은 프로젝트에서 CLI inspect tree·node와 MCP inspect_tree·inspect_node를 대조했다. `python3 verify.py`는 캡처한 순서·영역과 노드의 이동, 번호, 오류를 검사한다. 파일명 xa는 Android, xi는 iOS, xw는 웹이다.

| 실행 대상 | 시작 | 숫자 입력 뒤 | 스크롤 뒤 | 실제 관찰 | CLI와 MCP |
| --- | --- | --- | --- | --- | --- |
| Android API 37.1 ARM64 AVD · Vite | [12개](xa-initial.json) | [revision 2](xa-edited.json) | [621px](xa-scroll.json) | [UIAutomator 처음](xa-initial.xml) · [이동](xa-scroll.xml) | [같음](xa-mcp.log) |
| iPhone 17 Pro iOS 26.2 Simulator · Rspack | [12개](xi-initial.json) | [revision 2](xi-edited.json) | [900px](xi-scroll.json) | [접근성 처음](xi-initial.ax) · [이동](xi-scroll.ax) | [같음](xi-mcp.log) |
| Chrome 159 400×740 · Vite | [12개](xw-initial.json) | [revision 7](xw-edited.json) | [338px](xw-scroll.json) | [직접 읽은 좌표](xw-initial.txt) · [편집](xw-edited.txt) · [이동](xw-scroll.txt) | [같음](xw-mcp.log) |

- 83625를 입력한 뒤 스크롤했다. 원시 [Android](xa-tree.txt)·[iOS](xi-tree.txt) 조사 파일과 세 플랫폼의 응답 및 개발 로그에 입력값, 제목, 버튼 텍스트가 없다. OS 접근성 자료는 별도이며 예제의 정적 이름을 포함한다. 두 모바일에서 마지막 버튼 ID는 18, parent는 9로 유지됐다. 버튼 위치를 볼 수 있는 영역으로 자르고 Android의 128픽셀과 iOS의 62포인트를 더한 뒤 OS 영역과 1물리픽셀 이내로 일치했다.
- 스크롤 후 처음 revision으로 [Android](xa-stale.json)·[iOS](xi-stale.json)를 다시 조회하면 STALE이다. 두 번째 빌드에서 예외를 낸 뒤도 [Android](xa-failed.json)·[iOS](xi-failed.json) 모두 STALE이다. 원복한 [Android](xa-recovered.json)·[iOS](xi-recovered.json)는 새 프로세스, 3세대, revision 5다. [Android 로그](xa.jsonl) · [iOS 로그](xi.jsonl) · [웹 로그](xw.jsonl).
- 별도 실행에서 스크롤 후 두 앱의 조사 파일을 같은 프로세스의 첫 제출 파일로 되돌렸다. [Android 직전](xa-beforeOld.json) · [거절](xa-old.json) · [다음 이동](xa-afterOld.json), [iOS 직전](xi-beforeOld.json) · [거절](xi-old.json) · [다음 이동](xi-afterOld.json)을 확인했다. 직전 번호를 소급해 재사용하지 않는다.
- [빌드 검사](builds.log)는 개발·일반 앱의 SHA-256과 .tree 문자열, iOS의 nm 심볼 수다. Android 앱의 공유 라이브러리는 심볼이 제거되어 같은 릴리스 대상의 feature별 Rust 정적 라이브러리를 llvm-nm으로 추가 대조했다. 공통 controls는 둘 다 1개, 조사 진입점은 개발 전용에서만 1개다.
- CLI 기본 검사 40개, 위 3건의 실행 세션 별도 대조, Rust fmt·workspace 및 cli-document-inspect Clippy, FFI 44개, runtime 선별 25개와 버튼 6개, FFI fixture 203개가 통과했다. 기존 3개는 제외됐다. 운영 기기나 OS 합성 지연은 측정하지 않았다.
