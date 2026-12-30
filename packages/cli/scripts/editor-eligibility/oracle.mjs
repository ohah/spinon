// 프레임워크 처리기와 분리해 Chrome의 문서 선택자만 읽는다.
import {browser} from '../record-host.mjs';

function sample(){
  const rows=[];
  const t=document.querySelector('input');
  function read(key,field=t){
    const selectors=[':read-only',':read-write',':placeholder-shown',':enabled',':disabled'];
    rows.push([key,...selectors.map(q=>Number(field.matches(q)))]);
  }
  read('default');
  t.placeholder='';
  read('empty');
  t.placeholder='Hint';
  read('hint');
  t.value=' ';
  read('space');
  t.value='';
  t.setAttribute('readonly','false');
  read('readonly');
  t.disabled=true;
  read('both');
  t.readOnly=false;
  read('disabled');
  t.disabled=false;
  for(const type of ['text','TEXT','search','tel','password','email','url','number','date',
    'datetime-local','time','month','week','color','checkbox','radio','range','submit',
    'hidden','button','file','reset','image','invalid']){
    t.type=type;
    t.value='';
    read(type);
  }
  for(const tag of ['textarea','button','select','div','p']){
    const field=document.createElement(tag);
    field.setAttribute('placeholder','Input');
    document.body.append(field);
    read(tag,field);
  }
  const group=document.createElement('fieldset');
  group.disabled=true;
  group.innerHTML='<legend><input placeholder></legend><input placeholder>';
  document.body.append(group);
  Array.from(group.querySelectorAll('input')).forEach((field,i)=>read('fieldset'+i,field));
  const area=document.createElement('div');
  area.contentEditable='true';
  area.innerHTML='<span>text</span><input readonly><button>Go</button><input disabled><p contenteditable="false">end</p>';
  document.body.append(area);
  [area,...area.children].forEach((field,i)=>read('editable'+i,field));
  return rows;
}

const host=await browser(k=>k==='app.js'?'':'<!doctype html><body><input></body>');
try{
  const device=await host.start();
  const rows=host.evaluate('('+sample.toString()+')()');
  console.log(JSON.stringify({device,rows},null,2));
}finally{await host.close();}
