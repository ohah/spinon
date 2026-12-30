import {image,tile} from '../asset-urls/fixture.mjs';

export const file='ui/asset.ts';
export const address='../'+image;
export const field="new URL('"+address+"',import.meta.url).href";
export const entry=`import {useState} from 'react'
export default function App(){
  const [src,set]=useState('')
  async function open(){set((await import('./ui/asset.ts')).picture)}
  return <div><button id="go" onClick={open}>Open</button>{src && <img id="spot" alt="Tile" src={src}/>}</div>
}`;
export const project={
  'spinon.json':JSON.stringify({schemaVersion:1,entry:'App.jsx',renderer:'document'}),
  'App.jsx':entry,
  [file]:'export const picture:string='+field,
  [image]:tile,
};
export const direct={...project,[file]:"import png from '"+address+"';export const picture:string=png"};
export const reference={
  'index.html':'<!doctype html><button id="go">Open</button><script type="module" src="./app.js"></script>',
  'app.js':`document.querySelector('#go').onclick=async()=>{
    const img=new Image();img.id='spot';img.src=(await import('./ui/asset.js')).picture;
    document.body.append(img);
  }`,
  'ui/asset.js':'export const picture='+field,
  [image]:tile,
};
