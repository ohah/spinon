import { checkImageRatio } from './image-ratio-checks.mjs';

checkImageRatio({ name: 'image-ratio', height: 48, ratio: 'auto 2 / 1', changedRatio: '1 / 1', styles: 48 });
checkImageRatio({ name: 'image-ratio-limits', height: 36, ratio: '2 / 1', changedRatio: '2 / 1', styles: 200 });
checkImageRatio({ name: 'image-percent-limits', height: 36, ratio: '2 / 1', changedRatio: '2 / 1', styles: 252, growth: 48 });
checkImageRatio({ name: 'image-math-limits', height: 36, ratio: '2 / 1', changedRatio: '2 / 1', styles: 168, growth: 48 });
checkImageRatio({ name: 'image-size-math', height: 36, ratio: '2 / 1', changedRatio: '2 / 1', styles: 168, growth: 48 });
