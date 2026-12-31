# D06 · 개발 검사 종료를 저장소 회귀 검사에 포함

2027-01-01 · [회귀 검사](../tools/ci/README.md) · [버튼](d06-button-close.md) · [빈 문서와 파일 선택](d06-mixed-picker-close.md) · [CSS 규칙 조회](d06-rules-close.md)

## 변경 전 기준

기존 CI에는 빈 문서와 파일 선택 대역 검사 파일이 들어 있지만 버튼과 CSS 규칙 조회의 두 새 파일이 빠져 있다. 브라우저 대역을 쓰는 단계에 두 파일을 한 번씩 추가한다. 이 단계는 OTA 전송 시간 검사와 겹치지 않아야 한다. 실제 Chrome과 모바일 기기를 띄우는 옵션은 사용하지 않는다.

변경 후에는 명령에 포함된 각 경로와 실행 순서를 확인하고 해당 명령을 그대로 실행한다. 대역의 통과 여부와 별도로 수집한 데스크톱 Chrome 측정 결과를 구분한다.

## 로컬 확인 결과

- [저장소 회귀 검사](../tools/ci/regression.sh)의 브라우저 대역 명령을 추출해 그대로 실행했다. 기존 아홉 파일의 순서를 유지하고 새 두 파일을 각각 한 번 포함했다. 다음 명령에서 OTA 수신 시간을 별도로 측정하는 순서를 유지했다.
- 첫 실행은 임시 검사 디렉터리에 시간 측정 기록과 CSS 필터·클리핑 입력이 없어 세 건이 시작하지 못했다. 같은 커밋의 누락 파일을 복원한 뒤 동일 명령으로 163건을 모두 통과했다. [문서 검사와 셸 오류 전달](../tools/ci/runtime-document.test.mjs) 13건과 셸 구문 검사도 통과했다.
- 이 단계는 실제 브라우저를 시작하지 않는다. 웹 관찰과 중단 결과는 [버튼](../spec/internal/evidence/d06-button-close-2027-01-01/README.md), [빈 문서와 파일 선택](../spec/internal/evidence/d06-mixed-picker-close-2027-01-01/README.md), [CSS 규칙 조회](../spec/internal/evidence/d06-rules-close-2027-01-01/README.md)에 기록했다.
