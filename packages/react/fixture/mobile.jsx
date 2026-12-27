import { createDocumentRoot } from '../src/document.mjs';
import { exercise } from './view.jsx';

const app = createDocumentRoot();
const check = exercise(app.render, () => document.documentElement);
const before = app.inspect();
check.replace();
if (before.commits !== 2 || before.targets.length !== 1 ||
    JSON.stringify(app.inspect()) !== JSON.stringify(before)) throw Error('함수만 바꿀 때 문서 변경');
globalThis.clickId = before.targets[0];
globalThis.documentCaseCheck = () => {
  if (JSON.stringify(check.trace) !== JSON.stringify(globalThis.expected)) {
    throw Error('Chrome과 다른 문서 ' + JSON.stringify(check.trace));
  }
};
globalThis.documentCaseRemove = () => {
  check.check();
  app.unmount();
  if (document.documentElement || app.inspect().targets.length) throw Error('마운트 해제 실패');
};
globalThis.documentCaseFinish = check.check;
globalThis.documentCaseReady = true;

globalThis.documentCaseReject = () => {
  app.render(<div id="stable">이전 문서</div>);
  const before = app.inspect();
  const stable = document.documentElement;
  let rejected = false;
  try { app.render(<div id="changed">{'x'.repeat(1048577)}</div>); }
  catch { rejected = true; }
  if (!rejected || !app.inspect().failed || app.inspect().commits !== before.commits ||
      stable !== document.documentElement || stable.id !== 'stable' || stable.textContent !== '이전 문서') {
    throw Error('거절된 묶음이 문서를 변경했습니다');
  }
};
