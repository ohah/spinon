import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {measurePacket} from './script-style-packet.mjs';
import {compile} from '../../packages/cli/src/bundle.mjs';
import {snapshot,webChunks} from '../../packages/cli/src/graph.mjs';

const tile=Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAF0lEQVR4nGP4z8DwHwwZGP7///+foQEAR0sIef1ucm8AAAAASUVORK5CYII=','base64');
const order=['spm-base.css','spm-theme.css','spm-card.css'];
export async function observeFiles({dir,page,publish,measure,packet}) {
  const previous=new Map(),rows=[];
  writeFileSync(join(dir,'tile.png'),tile);
  writeFileSync(join(dir,'App.jsx'),"import c from './card.module.css';"+
    "export default function App(){return <div className={c.card} id='box'>Example</div>}");
  writeFileSync(join(dir,'card.module.css'),'.card{composes:row from "./theme.module.css";composes:ink from "./base.module.css"}');
  writeFileSync(join(dir,'theme.module.css'),'.row{composes:box from "./base.module.css";color:green}');
  for (const margin of [9,27]) {
    // 이름과 의존성 변환에 기대지 않고 두 적용 순서를 실제 색으로 구분한다.
    const base='.box{height:32px;margin-left:'+margin+'px;background-image:url("./tile.png")}.ink{color:red}';
    const theme='.row{color:green}';
    writeFileSync(join(dir,'base.module.css'),base);
    async function independent(name,css) {
      publish(name,{'tile.png':tile,'index.html':'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1">'+
        '<style>'+css+'</style><div class="card row box ink" id="box">Example</div>'});
      return measure(page,name,'#box');
    }
    const reference=await independent('reference',base+theme);
    const reversed=await independent('reversed',theme+base);
    assert.deepEqual(reference,{x:8+margin,width:304-margin,height:32,color:'rgb(0, 128, 0)',text:'Example'});
    assert.deepEqual(reversed,{...reference,color:'rgb(255, 0, 0)'});
    const builds=[];
    for (const bundler of ['vite','rspack']) {
      const web=await compile(dir,'web','production',bundler,true,'document');
      const {styleImports}=await webChunks(web);
      assert.deepEqual(styleImports.map(s=>s.resourceId),order);
      assert.equal(styleImports[2].classes.card,'spm_4_card_card spm_5_theme_row spm_4_base_box spm_4_base_ink');
      assert.deepEqual(web.files['tile.png'],tile);
      publish(bundler,web.files);
      const rendered=await measure(page,bundler,'#box');
      assert.deepEqual(rendered,reference);
      const mobile=[];
      for (const platform of ['android','ios']) {
        const {files,images,css,font,sheets,styleImports:imports}=await compile(dir,platform,'production',bundler,true,'document');
        assert.deepEqual(imports,styleImports);
        const graph=snapshot(files,platform,'dev.spinon.notes','runtime:0.1.0',images,css,font,sheets);
        const resources=graph.manifest.resources;
        const get=id=>resources.find(r=>r.id===id);
        const image=resources.filter(r=>r.kind==='image');
        assert.equal(image.length,1);
        assert.deepEqual(get('app.css').references.map(e=>e.resourceId),order);
        assert.deepEqual(get(order[0]).references,[{kind:'asset-url',resourceId:image[0].id}]);
        const key=bundler+platform,prior=previous.get(key);
        const item={platform,image:image[0].id};
        if (prior) {
          const old=prior.manifest.resources;
          assert.deepEqual(resources.map(r=>r.id),old.map(r=>r.id));
          item.changed=resources.filter((r,i)=>r.objectId!==old[i].objectId).map(r=>r.id);
          assert.deepEqual(item.changed,[order[0]]);
          if (packet) item.packet=await measurePacket(dir,key,prior,graph,order[0]);
        }
        previous.set(key,graph);
        mobile.push(item);
      }
      builds.push({bundler,styleImports,rendered,mobile});
    }
    rows.push({margin,reference,reversed,builds});
  }
  return rows;
}
