import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync,readdirSync } from 'node:fs';
import { join } from 'node:path';

const hash=bytes=>createHash('sha256').update(bytes).digest('hex');
const types={js:'javascript',map:'sourceMap',css:'stylesheet',ttf:'font',html:'html',png:'image'};
const font=readFileSync(new URL('../../../tests/fixtures/resources/c15/Ahem.ttf',import.meta.url));
const png=readFileSync(new URL('../../../assets/spinon-icon-192.png',import.meta.url));
const dirs=process.argv.slice(2);
assert.ok(dirs.length);
for (const dir of dirs) for (const platform of ['web','android','ios']) {
  const root=join(dir,platform);
  const load=name=>readFileSync(join(root,name));
  const analysis=JSON.parse(load('analysis.json'));
  const {files,totals,stages}=analysis;
  assert.equal(analysis.schemaVersion,1);
  assert.equal(analysis.platform,platform);
  assert.equal(analysis.mode,'production');
  for (const value of [stages.bundleMs,stages.writeMs]) assert.ok(Number.isFinite(value) && value>=0);
  const expected=new Map();
  if (platform==='web') {
    for (const name of readdirSync(root)) {
      if (!['analysis.json','report.json'].includes(name)) expected.set(name,load(name));
    }
    const [image]=analysis.embedded.files;
    assert.equal(analysis.embedded.files.length,1);
    const text=expected.get(image.owner).subarray(image.offset,image.offset+image.bytes);
    assert.equal(image.sha256,hash(text));
    assert.equal(text.toString(),'data:image/png;base64,'+png.toString('base64'));
    assert.equal(image.contentSha256,hash(png));
    assert.deepEqual(analysis.embedded.totals.image,{count:1,bytes:text.length,contentBytes:png.length});
  } else {
    const manifest=JSON.parse(load('manifest.json'));
    const disk=new Map(readdirSync(join(root,'objects')).map(id=>[id,load('objects/'+id)]));
    for (const [id,bytes] of disk) assert.equal(id,hash(bytes));
    for (const r of manifest.resources) expected.set(r.id,disk.get(r.objectId.slice(7)));
    assert.equal(expected.size,manifest.resources.length);
    assert.equal(disk.size,new Set(manifest.resources.map(r=>r.objectId)).size);
    for (const name of readdirSync(join(root,'maps'))) expected.set('maps/'+name,load('maps/'+name));
  }
  const sums=Object.fromEntries(Object.values(types).map(kind=>[kind,{count:0,bytes:0}]));
  let total=0;
  for (const file of files) {
    const {name,kind}=file;
    const bytes=expected.get(name);
    assert.ok(bytes && expected.delete(name));
    assert.equal(kind,types[name.split('.').at(-1)]);
    assert.equal(file.bytes,bytes.length);
    assert.equal(file.sha256,hash(bytes));
    if (kind==='font') assert.deepEqual(bytes,font);
    if (kind==='image') assert.deepEqual(bytes,png);
    if (kind==='sourceMap') assert.equal(JSON.parse(bytes).file,name.split('/').at(-1).slice(0,-4));
    sums[kind].count++;
    sums[kind].bytes+=bytes.length;
    total+=bytes.length;
  }
  assert.equal(expected.size,0);
  assert.equal(sums.javascript.count,sums.sourceMap.count);
  assert.ok(sums.javascript.count>1);
  assert.equal(sums.font.count,1);
  assert.equal(sums.stylesheet.count,1);
  assert.equal(sums.image.count,Number(platform!=='web'));
  assert.equal(analysis.bytes,total);
  assert.deepEqual(totals,sums);
  console.log(analysis.bundler,platform,files.length,sums.javascript.count,sums.stylesheet.bytes,sums.font.bytes,total);
}
