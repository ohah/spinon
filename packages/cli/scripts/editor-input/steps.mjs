import {inputSteps} from '../input-range/steps.mjs';

// Android의 같은 조합 문자 재지정과 길이가 같은 다른 문자로 교체하는 동작을 구별한다.
export function editorSteps(platform){
  return platform==='android'?inputSteps.flatMap(step=>step.step==='mark'?[
    step,{step:'same',insert:'한',compose:true},{step:'other',insert:'녕',compose:true},
  ]:[step]):inputSteps;
}
