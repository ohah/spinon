import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';

test('아홉 요소 검사는 빌드가 달라지면 앱을 띄우거나 결과 폴더를 만들기 전에 거절한다', t=>{
  const directory = mkdtempSync(join(tmpdir(),'spinon-record-'));
  t.after(()=>rmSync(directory,{recursive:true,force:true}));
  const output = join(directory,'evidence');
  const args = [fileURLToPath(new URL('../scripts/check-record.mjs',import.meta.url)),directory,output];
  const files = ['app.js','app.js.map','index.html'].map(name=>{
    const bytes = Buffer.from(name);
    writeFileSync(join(directory,name),bytes);
    return {name,bytes:bytes.length,sha256:createHash('sha256').update(bytes).digest('hex')};
  });
  const report = {platform:'web',bundler:'vite',mode:'production',renderer:'document',files};
  writeFileSync(join(directory,'report.json'),JSON.stringify(report));
  for (const {name} of files) {
    writeFileSync(join(directory,name),'x'.repeat(name.length));
    const result = spawnSync(process.execPath,args,{encoding:'utf8'});
    assert.equal(result.status,1);
    assert.match(result.stderr,/ERR_ASSERTION/);
    assert.equal(existsSync(output),false);
    writeFileSync(join(directory,name),name);
  }
});
