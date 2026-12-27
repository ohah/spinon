import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { bundle } from '../bundle.mjs';

const { code, report } = await bundle('scheduler-live.js');
assert.ok(report.modules.includes('node_modules/scheduler/cjs/scheduler.production.js'));
assert.ok(!code.includes(')SPINON"') && !code.includes('\0'));
writeFileSync(process.argv[2], 'static constexpr char kScheduler[] = R"SPINON(' + code + ')SPINON";\n');
console.log('scheduler.sha256=' + report.sha256);
