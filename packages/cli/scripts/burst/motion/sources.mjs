import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {execFileSync} from 'node:child_process';
import {digest} from '../../../src/graph-files.mjs';
import {renderSources} from '../replace/inputs.mjs';

export function sources(){
  const files=['../replace/spinon.json','../replace/App.css','App.jsx','capture.mjs','MotionTestSurface.java',
    '../../../native/SpinonActivity.java','../../../native/SpinonPendingTaps.java',
    '../../../../../spikes/js-compat/counter-app/build.sh'];
  return {...renderSources(),...Object.fromEntries(files.map(file=>[file,digest(readFileSync(new URL(file,import.meta.url)))]))};
}
export function dexReport(path){
  const code=execFileSync('unzip',['-p',path,'classes.dex'],{maxBuffer:8*1024*1024});
  assert.equal(code.subarray(0,4).toString(),'dex\n');
  const markers=['Ldev/spinon/counter/SpinonActivity;','Ldev/spinon/counter/MotionTestSurface;',
    'spinon-motion.json','Ldev/spinon/counter/CancelTestSurface;'];
  return {sha256:digest(readFileSync(path)),dex:digest(code),found:markers.filter(m=>code.includes(m))};
}
