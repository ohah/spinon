import assert from 'node:assert/strict';
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {compile} from '../src/bundle.mjs';
import {compileFramework} from '../src/frameworks.mjs';

const source=readFileSync(new URL('../../platform/src/touch.mjs',import.meta.url),'utf8');
const png=readFileSync(new URL('../../platform/src/png.mjs',import.meta.url),'utf8');
const setup="import {guardButtonTaps} from '@spinon/platform/touch';import {createPngCache} from '@spinon/platform/png';guardButtonTaps();createPngCache('https://static.example.org');";
const apps={
  react:['App.jsx',setup+'export default function App(){return <button>확인</button>}'],
  vue:['App.vue','<script setup>'+setup+'</script><template><button>확인</button></template>'],
  svelte:['App.svelte','<script>'+setup+'</script><button>확인</button>'],
};
for(const [framework,[file,code]] of Object.entries(apps)){
  for(const bundler of ['vite','rspack'])test(framework+' '+bundler+' 터치 보호와 PNG 모듈의 원본과 경로',async t=>{
    const dir=mkdtempSync(join(tmpdir(),'spinon-touch-bundle-'));
    t.after(()=>rmSync(dir,{recursive:true,force:true}));
    writeFileSync(join(dir,file),code);
    for(const platform of ['web','android','ios']){
      const build=framework==='react'?
        await compile(dir,platform,'production',bundler,false,'document'):
        await compileFramework(dir,platform,'production',framework,bundler);
      const map=JSON.parse(build.map);
      for(const [name,original] of [['spinon/touch.mjs',source],['spinon/png.mjs',png]]){
        assert.equal(map.sources.filter(s=>s===name).length,1);
        assert.equal(map.sourcesContent[map.sources.indexOf(name)],original);
        assert.ok(build.report.modules.includes(name));
      }
    }
  });
}
