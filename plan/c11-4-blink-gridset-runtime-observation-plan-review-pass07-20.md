# C11.4 Blink GridSet 계획 pass07: 최신·과거 호스트 표본 구분 검토

**검토 대상 plan SHA-256:** `0955aaa762ba2bb35c3fa8e65ae70a3dd86dd6c4f2d8d623bd83bb02cf6d948d`

| # | 적대적 관점 | 결과 |
|---:|---|---|
| 1 | 검토 기록이 실제 수정된 계획 파일을 가리키는가 | 검토 직전 계획 파일에서 위 SHA-256을 다시 계산했다. |
| 2 | pass02를 최신 표본으로 잘못 읽게 되는가 | 절 제목에 과거 기록임을 명시하고 pass02를 과거 표본으로 설명한다. |
| 3 | pass02의 원래 측정치가 사라지거나 변경되는가 | 기존 기록 71.91 GiB와 77.18 GB를 유지하고 원본 snapshot 링크를 보존한다. |
| 4 | pass03가 현재 표본인지 계획에서 찾을 수 있는가 | 앞쪽 최신 호스트 요약과 이 절의 링크가 pass03 snapshot을 가리킨다. |
| 5 | `df`와 APFS 컨테이너 여유를 더해 중복 계산하는가 | 서로 다른 계층의 값으로 구분하고 합산하지 않는다. |
| 6 | GiB와 GB 단위를 바꾸거나 혼동하는가 | `df`는 72.80 GiB, APFS는 78.17 GB로 snapshot 원 단위를 유지한다. |
| 7 | 새 pass03 수치가 원시 표본과 일치하는가 | pass03 문서의 KiB·byte 원시값 및 환산값과 대조했다. |
| 8 | pass03의 측정 시각을 pass02에 소급하는가 | pass02는 별도의 과거 기록으로 표시하고 pass03의 측정 시각은 원본 snapshot에 남긴다. |
| 9 | 저장 공간만으로 Chromium fetch를 허가하는가 | 같은 타깃의 예산이 없으므로 fetch gate를 닫아 둔다. |
| 10 | GN 생성이나 빌드가 실행된 것으로 오해되는가 | 계획 문구는 둘 다 실행하지 않았다고 명시하고 gate도 닫아 둔다. |
| 11 | Chromium source·DEPS 크기를 측정한 것으로 과장하는가 | 둘 다 미측정이며 디스크 free 값이 이를 대신하지 않는다고 적는다. |
| 12 | 빌드 peak 중간 산출물이 예산에서 빠지는가 | clean build peak를 별도 미측정 입력으로 유지한다. |
| 13 | 보존할 binary·trace 산출물 크기를 빠뜨리는가 | 보존 산출물 예산 미측정 상태를 그대로 둔다. |
| 14 | local reserve가 숫자 없이 통과 처리되는가 | 별도 여유 공간 기준을 미측정으로 두고 자원 관문을 닫는다. |
| 15 | 수정이 고정 Chromium revision을 바꾸는가 | revision `6dc9bc3bdaea5c35ed6d41fceab2f7a3a2227c4f`를 유지한다. |
| 16 | 플랫폼이나 GN target이 바뀌는가 | macOS arm64와 `//content/shell:content_shell`을 그대로 유지한다. |
| 17 | 디버그 프로필을 공식·브랜드 빌드로 혼동하는가 | `is_official_build=false`, `is_chrome_branded=false` 설정은 변경하지 않는다. |
| 18 | Debug/component와 심볼 설정이 달라지는가 | Debug·component 및 `symbol_level=1` 설정을 유지한다. |
| 19 | pass06 계획 검토 기록을 새 pass07 검토가 대체하거나 숨기는가 | pass06을 보존하고 pass07을 별도 추가해 변경된 계획 해시를 검토한다. |
| 20 | C11.4 완료·전체 CSS 지원·버전 상승으로 확대 해석되는가 | 완료 상태·78/214·계약 0.1.0은 바꾸지 않고 호스트 표본 기록만 정정한다. |

## 판정

계획의 pass02 표본을 역사 기록으로 분명히 하고 pass03를 최신 읽기 전용 표본으로 연결했다. 같은 Chromium 타깃의 source/DEPS, clean build peak, 보존 산출물 및 별도 여유 공간 기준은 여전히 미측정이므로 fetch·GN 생성·build gate는 닫혀 있다. C11.4 완료나 전체 CSS 지원을 주장하지 않는다.
