// 텍스트 변경 없이 편집기에서 움직인 경우와 변경을 동반한 위치를 따로 기록한다.
export const noticeSteps=[
  {step:'range',range:[1,3]},
  {step:'same',range:[1,3]},
  {step:'caret',range:[3,3]},
  {step:'expand',range:[0,4]},
  {step:'replace',insert:'Q'},
];
