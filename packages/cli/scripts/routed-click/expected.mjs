// 화면 문구의 끝 네 칸은 처리기 누계, 위치, 이동 누계, 뒤로 가기 가능 여부다.
export const targets=['Visit','Visit','Return','Visit','Visit','Return','Visit'];
export const expected=[
  'Log 0 - 0 / 0 0',
  'Log 1 CPXF 1 / 0 0',
  'Log 2 CAXF 2 /news 1 1',
  'Log 3 CAF 3 / 2 0',
  'Log 4 CSF 3 / 2 0',
  'Log 5 CAXF 4 /news 3 1',
  'Log 6 CAXF 5 /news 3 1',
  'Log 7 AF 6 /news 4 1',
];
