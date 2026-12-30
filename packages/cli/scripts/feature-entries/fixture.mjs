import {project as folders,save as write} from '../style-folders/fixture.mjs';

export {reference,styles,edit} from '../style-folders/fixture.mjs';
export const runtimeId='runtime:0.1.0:feature-styles';
export const feature={id:'panel',entrySourceKey:'ui/panel/show.js'};
export function config(featureEntries=[feature]){
  return JSON.stringify({schemaVersion:1,entry:'App.jsx',renderer:'document',featureEntries});
}
export const project={...folders,'spinon.json':config()};
export const save=(dir,files=project)=>write(dir,files);
