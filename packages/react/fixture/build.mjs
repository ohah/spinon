import { build } from 'vite';
import { resolve } from 'node:path';
import { mkdir, writeFile } from 'node:fs/promises';

const out = resolve(process.argv[2]);
for (const mode of ['development', 'production']) {
  const dir = resolve(out, mode);
  await mkdir(dir, { recursive: true });
  await writeFile(resolve(dir, 'index.html'),
    '<!doctype html><meta charset="utf-8"><main id="mount"></main><script src="./web.js"></script>');
  for (const name of ['mobile', 'web']) {
    const result = await build({
      configFile: false, envFile: false, root: import.meta.dirname, mode,
      define: { 'process.env.NODE_ENV': JSON.stringify(mode) },
      oxc: { jsx: { runtime: 'automatic' } },
      build: {
        write: false, minify: false, target: 'es2022',
        lib: { entry: resolve(import.meta.dirname, name + '.jsx'), name: 'Fixture', formats: ['iife'] },
      },
    });
    const [chunk] = result[0].output;
    await writeFile(resolve(dir, name + '.js'), chunk.code);
  }
}
