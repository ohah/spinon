import {readFileSync} from 'node:fs';
import {digest} from '../../../src/graph-files.mjs';

export const reasonProfiles=['replace','resize','rename'];
export const windowProfiles=['retained','evicted','moved'];
export function windowInput(profile,file){
  const name={'App.css':'Boundary.css','App.jsx':'Boundary.jsx','spinon.json':'spinon.json'}[file];
  const input=readFileSync(new URL(name,import.meta.url));
  if(file!=='App.jsx')return input;
  const count={retained:242,evicted:243,moved:0}[profile];
  return Buffer.from(input.toString().replace('const padding=242;', 'const padding='+count+';')
    .replace('const move=false;', 'const move='+(profile==='moved')+';'));
}

export function sizeSources(){
  const hash=path=>digest(readFileSync(new URL(path,import.meta.url)));
  return {
    'inspect.rs':hash('../../../../../crates/spinon-ffi/src/runtime_gpu/ffi/inspect.rs'),
    'tree.mjs':hash('../../../src/tree.mjs'),
    'pressure.mjs':hash('../pressure.mjs'),
    'run.mjs':hash('run.mjs'),
    'inputs.mjs':hash('inputs.mjs'),
    'tap-stream.py':hash('../tap-stream.py'),
  };
}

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
