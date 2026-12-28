import { verifyMobile } from '../../renderer/fixture/mobile.mjs';
import { createDocumentRoot } from '../src/document.mjs';
import { exercise } from './view.mjs';
import Stable from './Stable.svelte';

const root = createDocumentRoot();
verifyMobile(root, exercise, () => root.mount(Stable).reject);
