import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { bundle } from '../bundle.mjs';

const { code, report } = await bundle('renderer.jsx');
assert.ok(report.modules.includes('node_modules/react-reconciler/cjs/react-reconciler.production.js'));
assert.ok(report.modules.includes('counter.jsx'));
assert.ok(!code.includes(')SPINON"') && !code.includes('\0'));
writeFileSync(process.argv[2], 'static constexpr char kRenderer[] = R"SPINON(' + code + ')SPINON";\n');
console.log('renderer.sha256=' + report.sha256);
