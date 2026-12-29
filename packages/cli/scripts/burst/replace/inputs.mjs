import {readFileSync} from 'node:fs';
import {digest} from '../../../src/graph-files.mjs';

export const reasonProfiles=['replace','resize','rename'];
export function application(profile,file){
  if(profile==='resize'&&file==='App.css')return 'Resize.css';
  if(file==='App.jsx'&&profile==='resize')return 'Resize.jsx';
  if(file==='App.jsx'&&profile==='rename')return 'Rename.jsx';
  return file;
}

export function renderSources(){
  const hash=(path)=>digest(readFileSync(new URL(path,import.meta.url)));
  const root='../../../../../crates/spinon-ffi/src/runtime_gpu/';
  return {
    'app.h':hash('../../../native/app.h'),
    'tap_frames.h':hash('../../../native/tap_frames.h'),
    'tap_history.rs':hash(root+'tap_history.rs'),
    'controls.rs':hash(root+'ffi/controls.rs'),
    'tap_probe.rs':hash(root+'ffi/tap_probe.rs'),
  };
}
