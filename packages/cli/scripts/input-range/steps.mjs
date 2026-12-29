// range는 기존 시험용 편집기에서 연결을 만드는 단계다. 앱의 범위 적용과 구분한다.
export const inputSteps=[
  {step:'range',insert:'0'},
  {step:'replace',insert:'한'},
  {step:'insert',insert:'2'},
  {step:'tail',insert:'끝'},
  {step:'mark',insert:'한'},
  {step:'finish'},
  {step:'echo',insert:'Q'},
  {step:'move',range:[2,3]},
  {step:'refresh',tap:'Tick'},
  {step:'repeat',tap:'Repeat'},
];
