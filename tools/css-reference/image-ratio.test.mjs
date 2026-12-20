import { checkImageRatio } from './image-ratio-checks.mjs';

checkImageRatio({ name: 'image-ratio', height: 48, ratio: 'auto 2 / 1', changedRatio: '1 / 1', styles: 48 });
checkImageRatio({ name: 'image-ratio-limits', height: 36, ratio: '2 / 1', changedRatio: '2 / 1', styles: 200 });
