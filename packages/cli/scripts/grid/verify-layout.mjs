import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {decodeRgbaPng} from '../../../../tools/css-reference/read-png-rgba.mjs';
import {digest} from '../../src/graph-files.mjs';

export async function verifyLayout({entry,projectURL,labels,colors,tags,displays,layout,countLines,tolerance}) {
  const file=fileURLToPath(entry),project=fileURLToPath(projectURL);
  const [path,selected,system]=process.argv.slice(2);
  const root=resolve(path);
  const bundlers=['vite','rspack'],platforms=['web','ios','android'];
  const json=(...parts)=>JSON.parse(readFileSync(join(root,...parts)));
  function sampleColors(png,scale,origin,boxes) {
    let error=0;
    for(const [index,hex] of colors) {
      const [x,y,w,h]=boxes[index];
      const expected=Buffer.from(hex+'ff','hex');
      const point=png.getPixel(Math.floor((x+w/2)*scale),Math.floor((y+h/2)*scale+origin));
      error=Math.max(error,...point.map((value,i)=>Math.abs(value-expected[i])));
    }
    return error;
  }

  function verify(bundler,platform) {
    const web=platform==='web',apple=platform==='ios';
    const scale=web?1:apple?3:2.625;
    const build=json(bundler,platform,'build.json');
    assert.equal(build.platform,platform);
    assert.equal(build.bundler,bundler);
    assert.equal(build.entry,digest(readFileSync(join(project,'App.jsx'))));
    assert.equal(build.css,digest(readFileSync(join(project,'App.css'))));
    if(web)assert.match(build.browser,/HeadlessChrome\/159\./);
    let previous,origin,maxError=0,colorError=0;
    const lines=[];
    for(let i=0;i<5;i++){
      const name='stage-'+i;
      const {rows,scene}=json(bundler,platform,name+'.json');
      const chrome=json(bundler,'web',name+'.json');
      const boxes=layout(i);
      const elements=scene.nodes.filter(n=>n.tag!=='#text'&&n.tag!=='main');
      assert.equal(scene.source,web?'dom':'gpu-submit');
      assert.equal(scene.platform,platform);
      assert.equal(scene.generation,i<2?1:2);
      assert.equal(scene.scale??1,scale);
      assert.deepEqual(elements.map(n=>n.tag),tags);
      assert.deepEqual(elements.map(n=>n.computed.display),displays);
      assert.deepEqual(chrome.rows.map(n=>n.tag),tags);
      if(countLines) assert.equal(chrome.lines,boxes[6][3]/24);
      const button=rows.find(n=>web?n.tag==='button':n.role?.endsWith('Button'));
      assert.ok(button.enabled);
      assert.equal(button.label,labels[[0,3].includes(i)?0:1]);
      const top=button.frame.y*(apple?scale:1)-boxes.at(-1)[1]*scale;
      origin??=top;
      assert.ok(Math.abs(top-origin)<=1);
      if(previous) {
        assert.equal(scene.app,previous.app);
        assert.equal(scene.pid,previous.pid);
        assert.ok(scene.revision>previous.revision);
        if(!web||i!==2)assert.ok(scene.frame>previous.frame);
        if(!web)assert.ok(scene.sceneKey.sequence>previous.sceneKey.sequence);
        assert.deepEqual(scene.nodes.map(n=>n.node),previous.nodes.map(n=>n.node));
      }
      for(const [j,node] of elements.entries()) {
        const {x,y,width,height}=chrome.rows[j].frame;
        for(const [k,value] of [x,y,width,height].entries()) {
          assert.ok(Math.abs(value-boxes[j][k])<tolerance,[bundler,platform,i,j,k,value,boxes[j][k]].join(' '));
          const error=Math.abs(value-node.bounds[k]/scale);
          assert.ok(error<(web?0.01:0.51),[bundler,platform,i,j,k,error].join(' '));
          maxError=Math.max(maxError,error);
        }
      }
      const png=decodeRgbaPng(readFileSync(join(root,bundler,platform,name+'.png')));
      const error=sampleColors(png,scale,origin,boxes);
      if(countLines)lines.push(countLines(png,scale,origin,boxes));
      colorError=Math.max(colorError,error);
      previous=scene;
    }
    return {bundler,platform,boxes:5*tags.length,maxError,origin,colors:5*colors.length,colorError,...(countLines&&{lines})};
  }

  if(selected && selected!=='--records-only'){
    assert.ok(bundlers.includes(selected)&&platforms.includes(system));
    const {compile}=await import('../../src/bundle.mjs');
    const {devCompiler}=await import('../../src/refresh.mjs');
    const {report}=await devCompiler(compile,project,system,selected,'document')();
    const build=json(selected,system,'build.json');
    assert.deepEqual(report.files,build.files);
    assert.deepEqual(report.modules.toSorted(),build.modules.toSorted());
  }else{
    const result=[];
    for(const bundler of bundlers)for(const platform of platforms){
      if(!selected) execFileSync(process.execPath,[file,root,bundler,platform],{stdio:'inherit'});
      result.push(verify(bundler,platform));
    }
    console.log(JSON.stringify(result,null,2));
    for(const row of result) {
      if(countLines) assert.deepEqual(row.lines,[2,1,1,2,1]);
      assert.ok(row.colorError<=1);
    }
  }
}
