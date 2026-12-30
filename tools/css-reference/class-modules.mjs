import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {measurePacket} from './script-style-packet.mjs';
import {compile} from '../../packages/cli/src/bundle.mjs';
import {snapshot,webChunks} from '../../packages/cli/src/graph.mjs';

export async function observeClasses({dir,page,publish,measure,packet,compose=false}) {
  const previous=new Map(),rows=[];
  async function boxes(base) {
    return [await measure(page,base,'#first'),await measure(page,base,'#second')];
  }
  for (const margin of [9,27]) {
    // 기준 화면은 생성된 클래스명이나 번들러의 산출물에 의존하지 않는다.
    publish('reference',{'index.html':'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1">'+
      '<style>#first{height:32px;color:green;margin-left:'+margin+'px}#second{width:78px;color:blue;height:21px}</style>'+
      '<main><div><div id="first">Example</div><div id="second">Next</div></div></main>'});
    const reference=await boxes('reference');
    assert.deepEqual(reference,[
      {x:8+margin,width:304-margin,height:32,color:'rgb(0, 128, 0)',text:'Example'},
      {x:8,width:78,height:21,color:'rgb(0, 0, 255)',text:'Next'},
    ]);
    const files={
      'App.jsx':"import styles,{featured} from './card.module.css';\nimport {card as row} from './row.module.css';\n"+
        "export default function App(){return <div><div id='first' className={styles.card+' '+featured}>Example</div>"+
        "<div id='second' className={row}>Next</div></div>}\n",
      'card.module.css':'.card {height:32px;color:red}\n.featured {margin-left:'+margin+'px;color:green}',
      'row.module.css':'.card {width:78px;color:blue;height:21px}',
    };
    if (compose) {
      files['App.jsx']=files['App.jsx'].replace("styles.card+' '+featured","featured");
      files['card.module.css']='.box{height:32px;color:red}.ink{color:green}'+
        '.card{composes:box ink}.featured{composes:card;margin-left:'+margin+'px}';
    }
    for (const [id,body] of Object.entries(files)) writeFileSync(join(dir,id),body);
    const builds=[];
    for (const bundler of ['vite','rspack']) {
      const web=await compile(dir,'web','production',bundler,true,'document');
      const {styleImports}=await webChunks(web);
      const [card,row]=styleImports;
      assert.notEqual(card.classes.card,row.classes.card);
      if (compose) {
        assert.equal(card.classes.featured,'spm_4_card_featured spm_4_card_card spm_4_card_box spm_4_card_ink');
        assert.ok(!web.files[card.resourceId].includes('composes'));
      }
      publish(bundler,web.files);
      const rendered=await boxes(bundler);
      assert.deepEqual(rendered,reference);
      const mobile=[];
      for (const platform of ['android','ios']) {
        const result=await compile(dir,platform,'production',bundler,true,'document');
        assert.deepEqual(result.styleImports,styleImports);
        const {files,images,css,font,sheets}=result;
        const graph=snapshot(files,platform,'dev.spinon.notes','runtime:0.1.0',images,css,font,sheets);
        for (const {resourceId,classes} of styleImports) {
          assert.equal(sheets.get(resourceId).source,web.files[resourceId]);
          for (const name of Object.values(classes)) {
            assert.ok(files['app.js'].includes(name));
            for (const token of name.split(' ')) assert.ok(web.files[resourceId].includes('.'+token));
          }
        }
        const key=bundler+platform;
        const prior=previous.get(key);
        const item={platform};
        if (prior) {
          const resources=graph.manifest.resources,old=prior.manifest.resources;
          assert.deepEqual(resources.map(r=>r.id),old.map(r=>r.id));
          item.changed=resources.filter((r,i)=>r.objectId!==old[i].objectId).map(r=>r.id);
          assert.deepEqual(item.changed,[card.resourceId]);
          if (packet) item.packet=await measurePacket(dir,key,prior,graph,card.resourceId);
        }
        previous.set(key,graph);
        mobile.push(item);
      }
      builds.push({bundler,styleImports,rendered,mobile});
    }
    rows.push({margin,reference,builds});
  }
  return rows;
}
