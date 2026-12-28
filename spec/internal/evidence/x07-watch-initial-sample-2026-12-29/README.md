# X07 · 생성 직후 첫 변경의 누락

[구현 전 판정](../../../../plan/x07-watch-initial-sample.md) · [기본 감시 설정](../../0141-macos-watch.md) · [재현 코드](../../../../packages/cli/test/fixtures/watch-first-sample.mjs)

macOS ARM64, Node 24.20.0, Vite 8.3.1, 기본 폴링 250ms에서 확인했다.

## 전체 검사에서 본 현상

계산 스타일 순회를 검증할 때 Node 테스트 286개 중 하위 파일 감지 검사만 실패했다. 첫 생성 후 같은 길이로 덮어썼지만 10초 안에 받은 입력은 Input.jsx의 add 한 건이었다. 같은 소스의 재실행에서는 286개가 통과했다. 당시 첫 폴링 시각은 기록되지 않아 아래 순서가 그 실패의 원인이었는지는 모른다.

## 순서 제어 실험

별도 프로세스의 Vite가 하위 폴더의 Input.jsx 생성을 보고할 때 aa를 bb로 덮어쓰고 수정 시각을 1초 앞으로 옮겼다. delayed에서는 이 파일에 한해 Node의 watchFile 등록을 덮어쓴 뒤에 시작했다. 같은 파일 번호와 길이, 앞선 수정 시각, 등록 직전의 새 상태를 검사했다. JSON의 sameBytes는 바이트 수의 일치 여부다. 변경 통지 수는 1.5초 뒤 확인했다.

| 실행 | 수정 전 | 수정 후 |
| --- | --- | --- |
| 기본 순서 | [1회](before-natural.json) | [1회](after-natural.json) |
| 첫 등록 지연 | [0회](before-delayed.json) | [1회](after-delayed.json) |

기본 순서 실행은 그때의 관측값이다. 지연 실험은 등록 전에 바뀐 내용이 첫 상태가 되는 경로를 분리한다. 수정 전에는 새 상태와 이후 상태가 같아서 폴링으로 변경을 알 수 없었다. 생성 통지 때의 상태와 한 번 더 비교해 누락을 막았다. Quiet.jsx는 수정하지 않았고 Closed.jsx를 다시 쓰자마자 닫은 뒤 600ms 동안 추가 통지가 없었다.

```sh
node packages/cli/test/fixtures/watch-first-sample.mjs
node packages/cli/test/fixtures/watch-first-sample.mjs delayed
node --test packages/cli/test/watch-project.test.mjs
```

마지막 명령의 검사 4개를 8차례 반복했다. 실제 하위 파일의 생성·덮어쓰기·삭제·복원과 종료, 폴링 설정, 첫 등록 지연을 포함한다. 별도로 프로젝트 밖의 파일과 감시자의 이벤트를 이용해 같은 상태의 늦은 알림과 다음 변경, 삭제·종료 시 취소를 구분했다. 원래의 10초 제한을 유지했다. 같은 메타데이터로 쓰는 경우나 모든 중간 편집, 실제 발생 빈도와 지연 상한은 판정하지 않는다.
