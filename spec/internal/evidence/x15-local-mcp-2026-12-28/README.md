# X15 · 프로젝트 한 개의 개발 세션 조회

[사전 기준](../../../../plan/x15-local-mcp.md) · [계약](../../../api/mcp.md) · [검사 코드](../../../../packages/cli/test/mcp.test.mjs)

2026-12-28 KST, Apple Silicon macOS에서 Node 24.20.0으로 별도 stdio 프로세스를 띄웠다. [S13](../s13-developer-cli-2026-12-27/README.md)의 환경에서 수정한 App.jsx로 별도 세션 세 개를 시작했다. 크롬은 DOM 버튼 클릭, Android API 37 ARM64는 adb 입력, iPhone 17 Pro iOS 26.2 시뮬레이터는 idb 탭을 사용했다.

| 입력 | 세 대상의 revision | 숫자 | 검사 출력 |
| --- | --- | --- | --- |
| 98에서 시작해 7씩 더하는 앱 | 1 | 98 | [첫 조회](mcp1.txt) |
| 한 번 누름 | 2 | 105 | [변경 후](mcp2.txt) |
| 기본 예제로 저장 후 전체 리로드 | 3 | 0 | [새 세대](mcp3.txt) |
| 한 번 누름 | 4 | 1 | [다시 입력](mcp4.txt) |

세션과 기기 목록, 설치 진단, 트리, 노드, 최근 로그, 빌드 시간을 CLI JSON과 대조했다. 2~4에서는 직전 revision의 STALE도 확인했다. 각 행에서 개발 세션과 같은 환경으로 다음 검사를 실행한다.

```sh
SPINON_COMPARE_PROJECT="$PWD/my-counter" node --test packages/cli/test/mcp.test.mjs
```

세션 종료 후 세션 목록과 이번에 설치한 개발 앱 목록은 비었다. 이후 프로젝트 설정 파일의 심볼릭 링크·크기 제한을 추가하고 [기본 6개 검사](mcp-final.txt)로 프로토콜 협상, 표준 입력 종료, 잘못된 경로, 타 프로젝트와 종료된 세션, 추가 필드, 초과 로그 요청 거부를 확인했다. 실기기나 공개 배포 환경은 검사하지 않았다.
