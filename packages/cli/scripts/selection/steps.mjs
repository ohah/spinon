// start와 end는 UTF-16 위치다. -1은 현재 문자열 끝이다.
export const steps=[
  {step:'range',range:[1,3]},
  {step:'tick'},
  {step:'expand',range:[1,3],insert:'x'},
  {step:'next',insert:'q'},
  {step:'shorten',range:[1,2],insert:'!'},
  {step:'seed',range:[0,-1],insert:'abc'},
  {step:'upper',range:[1,1],insert:'w'},
  {step:'echo',range:[1,3],insert:'f'},
  {step:'emoji',range:[1,2],insert:'y'},
  {step:'mark',range:[1,3],insert:'한'},
  {step:'finish'},
  {step:'tail',insert:'끝'},
  {step:'empty',range:[0,-1],insert:'Z'},
  {step:'last',insert:'ok'},
];
