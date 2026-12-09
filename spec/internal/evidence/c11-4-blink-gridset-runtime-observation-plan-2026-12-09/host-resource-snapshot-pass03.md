# C11.4 Blink 진단 host resource snapshot · 2026-12-09 pass03

**측정 시각:** 2026-12-09 13:36:54 KST · 읽기 전용

| 항목 | 결과 |
|---|---|
| Architecture | `arm64` |
| Xcode | `26.2`, build `17C52` |
| Developer directory | `/Applications/Xcode.app/Contents/Developer` |
| Data volume 용량 | `971,350,180 KiB` |
| Data volume 사용량 | `851,246,928 KiB` |
| Data volume `df -Pk` available | `76,337,696 KiB` (`72.80 GiB`) |
| APFS container free | `78,169,800,704 bytes` (`78.17 GB`) |
| repo-local `depot_tools` revision | `41c9bd890277c2f551499d171d215dfdf5dab97d` |
| repo-local `depot_tools` worktree | clean |
| repo-local Chromium checkout / `content_shell` | `build/` 아래에서 찾지 못함 |
| pinned profile | macOS arm64, Debug component, `symbol_level = 1`, `//content/shell:content_shell` |

## 판정 범위

이 표본은 현재 host 용량과 도구 checkout만 기록한다. Chromium source/DEPS checkout, GN 생성, target build는 실행하지 않았다. 같은 revision·GN args·target의 source/DEPS 크기, clean build peak, 보존 binary·trace 크기는 여전히 미측정이다. `72.80 GiB` 가용량은 target budget이나 허가가 아니며, 이전 pass02보다 조금 늘어난 공간도 target 예산을 대신하지 않는다. 따라서 fetch·GN generation·build gate는 닫혀 있다.
