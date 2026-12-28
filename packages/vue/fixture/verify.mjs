import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { verify } from '../../renderer/fixture/verify.mjs';
import { compile } from '@vue/compiler-dom';
import { build } from 'vite';

const input = await readFile(join(import.meta.dirname,'view.html'),'utf8');

async function bundle(name, mode) {
  const {code} = compile(input,{ mode:'module', hoistStatic:false,
    runtimeModuleName:name === 'web' ? '@vue/runtime-dom' : '@vue/runtime-core' });
  const virtual = join(import.meta.dirname,'view.compiled.mjs');
  const result = await build({
    configFile:false,envFile:false,root:import.meta.dirname,mode,logLevel:'error',
    plugins:[{
      name:'spinon-vue-fixture',
      resolveId(id) { if (id === 'spinon:template') return virtual; },
      load(id) { if (id === virtual) return code; },
    }],
    define:{
      'process.env.NODE_ENV':JSON.stringify(mode),
      __VUE_OPTIONS_API__:true,__VUE_PROD_DEVTOOLS__:false,__VUE_PROD_HYDRATION_MISMATCH_DETAILS__:false,
    },
    build:{write:false,minify:mode==='production',target:'es2022',
      lib:{entry:join(import.meta.dirname,name+'.mjs'),name:'Fixture',formats:['iife']}},
  });
  assert.equal(result[0].output.length,1);
  return result[0].output[0].code;
}

await verify('vue',bundle,['new','new']);
