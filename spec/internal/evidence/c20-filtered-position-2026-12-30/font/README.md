# 형제 순번 예제의 글꼴을 고정한 대조

2026-12-30 · [다섯 단계의 원래 결과](../README.md) · [실패한 Ubuntu 실행](https://github.com/ohah/spinon/actions/runs/52681602800/job/163036754397)

450897934의 Ubuntu 24.04 검사에서 형제 순번을 조회한 뒤 상자를 만들 때 7번 문단의 글리프 배치가 실패했다. [런타임의 글꼴 선택](../../../../../crates/spinon-text-layout/src/engine/fonts.rs)은 Apple과 Android에서만 시스템 글꼴을 탐색한다. 예제에는 첫 div와 span 사이에 실제 텍스트 노드가 있다.

macOS ARM64에서 격리한 사본의 `new_for_runtime()`이 시스템 글꼴을 쓰지 않도록 Apple 분기의 `new_with_system_font_discovery(true)` 인자만 false로 바꿔 [같은 오류](before.log)를 확인했다. 이 진단 변경은 제품에 포함하지 않았다.

1. [시험용 Ahem](../../../../../tests/fixtures/resources/c15/Ahem.ttf)을 매번 새로 계산하는 작업자와 앞선 결과를 쓰는 작업자에 모두 등록하고 body의 글꼴로 지정했다. 시스템 탐색을 끈 [격리 실행](without-system.log)과 원래 구현을 복원한 [일반 실행](runtime.log)에서 조회와 상자 결과가 같았다.
2. [Chrome 159 실행](chrome.json)에는 같은 파일을 로드했다. 16px에서 네 글자의 너비가 64px임을 확인하고 320×480, 배율 1에서 관찰했다. HTML은 글꼴 지정만 달라졌다. 텍스트와 span은 원래 자리에 있다.
3. [비교 검사](../../../../../tools/css-reference/verify-filtered-position.mjs)는 글꼴의 해시와 원래 기록을 확인하고, 다섯 단계의 검색 순서와 25개 상자의 가로 위치, 너비, 높이를 대조한다. 로그에는 진단, 관찰 행과 결과만 발췌했다.

모바일 기본 글꼴의 적합성, 글자 모양과 기준선은 이 검사로 판정하지 않는다.
