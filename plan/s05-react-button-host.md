# S05.2 · React 버튼 하나의 문서와 핸들러 수명

첫 비교 대상은 [S05.1 검증 행렬](../spec/internal/0023-s05-event-delivery.md#s052-실행-전-고정-검증-행렬) 중 HostCommit 이후 JS 소유자 경로다. [R12 카운터](../spikes/js-compat/counter.jsx)의 웹 버튼은 React DOM 19.2.8과 Chrome 159에서 0 → 1 → 제거로 관측됐다. 이전 모바일 경로는 메모리 객체만 바꾸고 Rust 문서가 비어 있었다. 아래 기준은 실제 표시 프레임·모바일 터치에 앞선 내부 검증이다.

- Android ARM64 AVD와 iOS ARM64 시뮬레이터의 실제 RuntimeSession에서 Vite 8.3.1·React 19.2.8·reconciler 0.33.0을 쓴다. 새 문서 한 개에 버튼과 문자 노드 하나를 같은 원자 묶음으로 생성한다. 한 번의 상태 갱신에는 같은 Node와 Text wrapper를 보존한다. 문서·표시 revision은 생성과 글 변경과 제거 각각 한 단계씩 증가하고 handler 교체만으로는 바뀌지 않는다.
- Rust 코어의 OwnerId 검사를 기준으로 DOM 소유자와 렌더러가 서로의 노드를 수정·이동·제거할 수 없어야 한다. 읽기는 같은 문서에서 가능하다. 마지막 명령에서 실패한 묶음은 앞 명령도 반영하지 않는다. 폐기한 ID는 재사용하지 않는다.
- 입력의 전반부는 범위 밖이다. 이미 선택한 노드 ID를 세션 dispatch로 직접 전달해 현재 handler만 한 번 호출한다. handler 교체·해제·재등록, throw 뒤 다음 호출, unmount 뒤 이전 대상, commit 실패 뒤 입력 차단을 확인한다. 실패한 commit의 새 handler와 이전 handler 어느 쪽도 호출하지 않는다.
- 공용 DOM event 객체와 여러 root, 앱에서 실제로 확인한 presentation 신호, frame generation과 revision 대조, UI nonblocking queue 접수, 좌표 hit test, 앱 onClick 공개 지원은 후속 검증에 남긴다. 이 근거만으로 S05.2를 완료 처리하지 않는다.
