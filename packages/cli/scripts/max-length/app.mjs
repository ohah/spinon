import {readFileSync} from 'node:fs';
import {cases} from './cases.mjs';

export function appFiles(driven){
  const examples=driven?cases.map(row=>row.slice(0,3)):[
    ['one',1,''],['zero',0,''],['long',1,'AB'],['lock',3,'',true],['open',1,''],['remove',null,'']
  ];
  const input=readFileSync(new URL('App.jsx',import.meta.url),'utf8');
  return {
    'App.jsx':input.replace('/*examples*/ []',JSON.stringify(examples)),
    'App.css':readFileSync(new URL('../keyboard/App.css',import.meta.url)),
    'spinon.json':JSON.stringify({schemaVersion:1,renderer:'document',entry:'App.jsx'})
  };
}
