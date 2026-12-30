import {readFileSync} from 'node:fs';
import {digest} from '../../../src/graph-files.mjs';
import {renderSources} from '../replace/inputs.mjs';

export function sources(){
  const files=['../spinon.json','../App.css','../App.jsx','capture.mjs','send.py','PendingView.inc',
    '../cancel/Touch.mm','../../../native/ios.mm','../../../native/ios_taps.h',
    '../../../../../spikes/js-compat/counter-app/build.sh'];
  return {...renderSources(),...Object.fromEntries(files.map(file=>[file,digest(readFileSync(new URL(file,import.meta.url)))]))};
}
export function binary(path){
  const data=readFileSync(path);
  const markers=['SpinonView','CancelTestView','CompletedTap','PendingTestView','pendingSample',
    'spinon-pending.json','SPINON_S08_PENDING'];
  return {sha256:digest(data),size:data.length,found:markers.filter(name=>data.includes(name))};
}
