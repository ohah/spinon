# C13.2 블록의 스크롤 끝 여백

[C12.5 왼쪽 고정 문서](../tests/fixtures/css/c12/position-sticky-left.html)에서 안쪽 가로 352px 요청이 350px에서 잘렸다. Chrome 159, 360×260, DPR 1에서 안쪽 scrollWidth는 612, clientWidth는 256, 끝은 356이다. 테두리를 제외한 256 안에 왼쪽 패딩 6, 자식 600, 오른쪽 패딩 6이 들어간다. 바깥은 556, 324, 232다.

## 비교와 통과 조건

- [관측](../tests/fixtures/css/references/c13-2-block-end-padding.json)의 순서는 clientWidth, clientHeight, scrollWidth, scrollHeight, scrollLeft, scrollTop이다. 원본의 두 영역에 각각 5000씩 요청하고 복귀한다. 안쪽 콘텐츠를 비운 뒤 안쪽 상자에 position relative를 지정하고, 한 자식의 style을 cases의 첫 열로 교체한다. nested에서는 10×10 자식 안에 600×360 손자를 둔다. clip은 그 자식에 overflow clip을 준다. asymmetric은 손자 없이 600×360 자식에 부모 오른쪽 패딩 15, 아래 패딩 13을 준다.
- 가로·세로의 여섯 값을 모두 정확히 맞춘다. 244×132와 245×133에서 최대 이동량 0과 1을 구별한다. 352 요청의 실제 이동은 352, 5000 요청은 356이다. 단일 축, 상대 이동 양방향, 숨김, 절대 위치, 손자 넘침과 잘림을 별도로 확인한다.
- 일반 블록과 flow-root의 직접 흐름 자식에 대해 부모와 자식의 정상 좌표 차이, 자식 끝의 고정 길이 여백, 부모의 사용 패딩으로 후보를 계산한다. 기존에 잘림을 적용한 실제 위치의 경계와 큰 값을 선택한다. 손자·절대 위치의 넘침에 패딩을 더하지 않는다. 뷰포트 전파, Flex·Grid 배치, 백분율·자동 여백, 음수 여백, 쓰기 방향과 공개 CSSOM은 이번 비교에서 제외한다. C13.2와 C12.5 전체는 계속 미완료다.
