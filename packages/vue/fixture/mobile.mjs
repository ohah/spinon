import { verifyMobile } from '../../renderer/fixture/mobile.mjs';
import { h, ref } from '@vue/runtime-core';
import { createDocumentRoot } from '../src/document.mjs';
import { exercise } from './view.mjs';

const root = createDocumentRoot();
verifyMobile(root, exercise, () => {
  const value = ref('이전 문서');
  root.mount({render:() => h('div',{id:'stable'},value.value)});
  return () => { value.value = 'x'.repeat(1048577); };
});
