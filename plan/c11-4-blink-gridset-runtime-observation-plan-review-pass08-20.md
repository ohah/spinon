# C11.4 Blink GridSet 계획 pass08: pinned fetch 방식·저장 공간 해석 검토

**검토 대상 plan SHA-256:** `ba093dac0acc72f8f31e5512e94d9ae6007a08ea492e1808151ec756d6aba84b`

| # | 적대적 관점 | 결과 |
|---:|---|---|
| 1 | 검토 대상 hash가 수정된 계획과 일치하는가 | 계획 파일의 SHA-256을 검토 후 다시 계산해 위 값과 대조했다. |
| 2 | Chromium revision이 바뀌었는가 | `6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f`를 유지한다. |
| 3 | 공식 약 30 GB 값이 빌드 peak처럼 기술되는가 | 선택형 Git cache mirror의 대략치로만 설명한다. |
| 4 | 30 GB의 적용 범위를 과장하는가 | macOS 안내의 `--git-cache`가 가져오는 저장소 mirror에 한정한다. |
| 5 | 공유 mirror와 개별 checkout을 혼동하는가 | 공유 object cache와 working tree를 별도 footprint로 구별한다. |
| 6 | 30 GB를 정확한 source checkout 값이라고 주장하는가 | 공식 문서의 대략치이며 정확한 checkout/DEPS bytes를 뜻하지 않는다고 명시한다. |
| 7 | optional fetch mode를 필수 요구량으로 취급하는가 | `--git-cache`가 선택 사항임을 분명히 적는다. |
| 8 | source working tree의 실제 크기가 확인됐다고 주장하는가 | source/DEPS working tree bytes는 계속 미측정으로 둔다. |
| 9 | clean `content_shell` target peak을 알게 됐다고 주장하는가 | pinned GN profile의 clean build peak은 미측정으로 유지한다. |
| 10 | `gclient sync --revision src@...`가 고정 source revision을 지정하는가 | 기존 depot_tools 도움말이 `src@revision` 형식과 `--revision` 동작을 확인한다. |
| 11 | pinned source에 대응하는 DEPS가 누락되는가 | 동일 sync가 source revision의 DEPS를 기준으로 하며, bytes는 여전히 측정 대상으로 둔다. |
| 12 | `gclient runhooks`와 CIPD/toolchain 용량이 예산에서 빠지는가 | hooks/toolchain은 별도 footprint gate 입력으로 추가했다. |
| 13 | hooks가 source budget보다 먼저 실행되는가 | `fetch`와 `gclient sync`에 `--nohooks`를 명시하고 별도 gate 뒤에 runhooks한다. |
| 14 | 보존할 baseline·계측 binary와 trace를 예산에서 누락하는가 | 보존 artifact 크기를 별도 미측정 입력으로 유지한다. |
| 15 | 별도 reserve 없이 가용 공간만으로 gate를 여는가 | reserve 기준이 없으므로 fetch·GN·build gate를 닫아 둔다. |
| 16 | `--no-history`가 DEPS나 working tree를 제외한다고 오해시키는가 | 이 옵션은 history만 생략하며 source·DEPS 예산은 별도로 요구한다. |
| 17 | `--git-cache` 미사용이 정확한 byte 예산을 해결한다고 주장하는가 | cache 전략만 고정하고 전체 footprint 미측정 상태는 유지한다. |
| 18 | GN args나 `//content/shell:content_shell`이 달라졌는가 | 고정 Debug/component profile과 target을 유지한다. |
| 19 | 공식 CSS 상태·계약 버전이 바뀌는가 | C11.4/C11 미완료, `78/214`, 내부 계약 `0.1.0`을 유지한다. |
| 20 | 출처가 고정 revision의 공식 안내로 연결되는가 | 계획은 같은 revision의 macOS build guide와 local depot_tools command help를 대조한다. |

## 판정

공식 안내의 약 30 GB 수치를 선택형 공유 Git cache로 한정하고, source/DEPS working tree·CIPD/hooks·target build peak·보존 artifact·reserve와 구분했다. 고정 revision 조사에는 전체 Git 이력이 필요하지 않아 gate 통과 후 `fetch --no-history --nohooks`와 pinned `gclient sync --revision`을 사용하도록 계획했지만, 이 선택은 정확한 footprint를 보증하지 않는다. 따라서 현재 host 표본만으로 fetch·GN·build gate를 열지 않는다.
