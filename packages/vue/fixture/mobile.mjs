import { h, ref } from '@vue/runtime-core';
import { createDocumentRoot } from '../src/document.mjs';
import { exercise } from './view.mjs';

const root = createDocumentRoot();
exercise(root, () => document.documentElement, root.flush).then(result => {
  const state = root.inspect();
  if (state.targets.length !== 1 || state.commits !== 2) throw Error('처리기 교체와 문서 버전');
  globalThis.clickId = state.targets[0];
  function compare(length) {
    if (JSON.stringify(result.trace) !== JSON.stringify(globalThis.expected.slice(0,length))) {
      throw Error('Chrome과 다른 문서 ' + JSON.stringify(result.trace));
    }
  }
  globalThis.documentCaseCheck = () => compare(2);
  globalThis.documentCaseRemove = () => {
    result.recordClick();
    compare(3);
    if (root.inspect().commits !== 3) throw Error('클릭 결과 발행 횟수');
    root.unmount();
    if (document.documentElement || root.inspect().targets.length) throw Error('문서 제거 실패');
  };
  globalThis.documentCaseFinish = result.check;
  globalThis.documentCaseReject = () => {
    const value = ref('이전 문서');
    root.mount({render:() => h('div',{id:'stable'},value.value)});
    const before = root.inspect().commits;
    const stable = document.documentElement;
    value.value = 'x'.repeat(1048577);
    return root.flush().then(() => { throw Error('실패할 변경이 승인됨'); }, () => {
      if (!root.inspect().failed || before !== root.inspect().commits ||
          stable !== document.documentElement || stable.textContent !== '이전 문서') {
        throw Error('거절된 묶음이 이전 문서를 변경함');
      }
      globalThis.vueRejectionConfirmed = true;
    });
  };
  globalThis.documentCaseReady = true;
}).catch(error => { globalThis.vueError = String(error); throw error; });
