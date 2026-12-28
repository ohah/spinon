import assert from 'node:assert/strict';
import { join } from 'node:path';
import { compile } from 'svelte/compiler';
import { build } from 'vite';
import { verify } from '../../renderer/fixture/verify.mjs';

async function bundle(name, mode) {
  const mobile = name === 'mobile';
  const result = await build({
    configFile:false,envFile:false,root:import.meta.dirname,mode,logLevel:'error',
    plugins:[{
      name:'spinon-svelte-fixture',
      transform(source,id) {
        if (!id.endsWith('.svelte')) return;
        const {js} = compile(source,{
          filename:id, generate:'client', dev:mode==='development',
          experimental:mobile ? {customRenderer:'@spinon/svelte/renderer'} : {},
        });
        assert.equal(js.code.includes('@spinon/svelte/renderer'),mobile);
        return {code:js.code,map:js.map};
      },
    }],
    define:{'process.env.NODE_ENV':JSON.stringify(mode)},
    build:{write:false,minify:mode==='production',target:'es2022',
      lib:{entry:join(import.meta.dirname,name+'.mjs'),name:'Fixture',formats:['iife']}},
  });
  assert.equal(result[0].output.length,1);
  return result[0].output[0].code;
}

await verify('svelte',bundle,['new']);
