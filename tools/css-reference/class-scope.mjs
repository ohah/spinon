import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {compile} from '../../packages/cli/src/bundle.mjs';
import {snapshot,webChunks} from '../../packages/cli/src/graph.mjs';

export async function observeScope({dir,page,publish,measure}) {
  const selectors=['#one','#two','#three'];
  const files={
    'App.jsx':"import c from './card.module.css';import {tag} from './list.module.css';"+
      "export default function App(){return <div id='frame'><div id='one' className={c.tag}>Box</div>"+
      "<div id='two' className={tag}>Row</div><div id='three' className='tag'>Other</div></div>}",
    'card.module.css':':local(.tag){height:32px;color:red}:global(.open) > :local(.tag){color:green;margin-left:9px}',
    'list.module.css':'.tag{color:blue;height:21px}.tag:global(.open){margin-left:20px}',
    'App.css':'.tag{height:14px;color:purple}',
  };
  for (const [file,source] of Object.entries(files)) writeFileSync(join(dir,file),source);
  publish('reference',{'index.html':'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1">'+
    '<style>#one{height:32px;color:red}.open>#one{color:green;margin-left:9px}#two{height:21px;color:blue}'+
    '#two.open{margin-left:20px}#three{height:14px;color:purple}</style><div id="frame">'+
    '<div id="one">Box</div><div id="two">Row</div><div id="three">Other</div></div>'});
  async function capture(base) {
    await measure(page,base,'#three');
    const states=[];
    for (const [parent,child] of [[false,false],[true,false],[true,true],[false,true],[false,false]]) {
      // 상태를 바꾸고 같은 문서에서 읽는다. 페이지를 다시 열면 클래스가 초기화된다.
      const {result}=await page.send('Runtime.evaluate',{returnByValue:true,expression:
        '(()=>{document.getElementById("frame").classList.toggle("open",'+parent+');'+
        'document.getElementById("two").classList.toggle("open",'+child+');'+
        'return '+JSON.stringify(selectors)+'.map(s=>{const n=document.querySelector(s);'+
        'const {x,width,height}=n.getBoundingClientRect();return {x,width,height,color:getComputedStyle(n).color,text:n.textContent}})})()'});
      assert.equal(result.value?.length,3);
      states.push({parent,child,elements:result.value});
    }
    return states;
  }
  const reference=await capture('reference');
  for (const {parent,child,elements} of reference) {
    assert.deepEqual(elements.map(n=>n.x),[parent?17:8,child?28:8,8]);
    assert.deepEqual(elements.map(n=>n.color),[parent?'rgb(0, 128, 0)':'rgb(255, 0, 0)','rgb(0, 0, 255)','rgb(128, 0, 128)']);
  }
  const builds=[];
  for (const bundler of ['vite','rspack']) {
    const web=await compile(dir,'web','production',bundler,true,'document');
    const {styleImports}=await webChunks(web);
    publish(bundler,web.files);
    const rendered=await capture(bundler);
    assert.deepEqual(rendered,reference);
    assert.deepEqual(styleImports.map(i=>i.classes),[{tag:'spm_4_card_tag'},{tag:'spm_4_list_tag'}]);
    const mobile=[];
    for (const platform of ['android','ios']) {
      const result=await compile(dir,platform,'production',bundler,true,'document');
      assert.deepEqual(result.styleImports,styleImports);
      const {files,css,images,font,sheets}=result;
      const graph=snapshot(files,platform,'dev.spinon.notes','runtime:0.1.0',images,css,font,sheets);
      const styles=graph.manifest.resources.filter(r=>r.kind==='stylesheet');
      assert.equal(styles.length,3);
      for (const {id,objectId} of styles) assert.equal(graph.files.get(objectId).toString(),web.files[id]);
      mobile.push({platform,styles});
    }
    builds.push({bundler,styleImports,rendered,mobile});
  }
  return {reference,builds};
}
