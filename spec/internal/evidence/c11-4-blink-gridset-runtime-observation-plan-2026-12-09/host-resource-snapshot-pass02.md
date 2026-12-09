# C11.4 Blink 진단 host resource snapshot · 2026-12-09

**측정 시각:** 2026-12-09 10:14:32 KST · 읽기 전용

| 항목 | 결과 |
|---|---|
| Architecture | `arm64` |
| Xcode | `26.2`, build `17C52` |
| Developer directory | `/Applications/Xcode.app/Contents/Developer` |
| Data volume `df -Pk` available | `75,367,492 KiB` (`71.91 GiB`) |
| APFS container free | `77,176,311,808 bytes` (`77.18 GB`) |
| repo-local `depot_tools` revision | `41c9bd890277c2f551499d171d215dfdf5dab97d` |
| `depot_tools` worktree | clean |
| repo-local `fetch --help` | exit `0` |
| repo-local `fetch` / `autoninja` / `gn` / `ninja` | executable launchers present; none found on `PATH` |

## 판정 범위

이 snapshot은 host의 현재 free-space와 tool presence만 기록한다. Chromium source/DEPS checkout 크기, 같은 macOS·arm64·GN args·`content_shell` target의 peak build directory, 보존 binary·trace, 별도 reserve를 측정하지 않았다. 따라서 이 자료는 fetch·GN generation·build 허가가 아니다.
