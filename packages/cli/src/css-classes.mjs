import {transform} from 'lightningcss';
import postcss from 'postcss';
import {Diagnostic,demand} from './common.mjs';
import {maskLocalPng} from './graph-background.mjs';
import {readStylesheet,unsupportedStyleIndex} from './graph-import.mjs';

const className=/\.([a-zA-Z_][\w-]*)/g;
const selector=/^(?:\.[a-zA-Z_][\w-]*|:(?:active|focus|hover|disabled|checked|first-child|last-child)|[\t\n\r\f ,>+~])+$/;

function rulesOf(source,file) {
  // 이름을 변환하기 전 원래 행과 열에서 외부 참조를 검사한다.
  const bad=unsupportedStyleIndex(maskLocalPng(source));
  if (bad>=0) {
    const lines=source.slice(0,bad).split(/\r\n?|\n/);
    throw new Diagnostic('BUILD','CSS Modules에는 지시문, 이스케이프와 로컬 배경 PNG 외의 URL을 사용할 수 없습니다.',
      {file,line:lines.length,column:lines.at(-1).length+1});
  }
  let sheet;
  try { sheet=postcss.parse(source,{from:file}); }
  catch(error) {
    throw new Diagnostic('BUILD','CSS Modules의 문법을 확인하세요.',{file,line:error.line,column:error.column});
  }
  const rules=sheet.nodes.filter(rule=>rule.type!=='comment');
  for (const rule of rules) {
    const {line,column}=rule.source.start;
    demand(rule.type==='rule' && selector.test(rule.selector) && !rule.raws.selector &&
      rule.nodes.every(n=>n.type==='comment' || n.type==='decl' && !/^(?:composes|compose-with)$/i.test(n.prop)),
      'BUILD','CSS Modules에는 로컬 클래스 선택자와 일반 선언만 사용할 수 있습니다.',{file,line,column});
  }
  return {rules,sheet};
}

// 빈 규칙에서도 클래스 이름을 추출하도록 선택자별로 같은 선언을 준다.
// 이 입력은 이름을 얻는 데만 쓰고 출력의 실제 선언과 주석은 원문에서 가져온다.
function localNames(rules,file,pattern) {
  const selectors=rules.map(rule=>rule.selector.replace(/[\r\n\f]/g,' ')+'{color:initial}').join('\n');
  let result;
  try {
    result=transform({filename:file,code:Buffer.from(selectors),cssModules:{
      pure:true,pattern,animation:false,grid:false,container:false,customIdents:false,
    }});
  } catch(error) {
    const {line,column}=rules[error.loc?.line-1]?.source.start??{};
    throw new Diagnostic('BUILD','CSS Modules의 로컬 클래스 선택자를 확인하세요.',{file,line,column});
  }
  demand(!result.warnings.length && result.exports,'BUILD','CSS Modules의 선택자를 확인하세요.',{file});
  return result.exports;
}

export function classModule(root,file,available) {
  const stem=file.slice(0,-'.module.css'.length);
  const id='spm-'+stem+'.css';
  const source=readStylesheet(root,file,available);
  const {rules,sheet}=rulesOf(source,file);
  const pattern='spm_'+stem.length+'_'+stem+'_[local]';
  const names=localNames(rules,file,pattern);
  const seen=new Set();
  for (const rule of rules) {
    const {line,column}=rule.source.start;
    rule.selector=rule.selector.replace(className,(_,key)=>{
      demand(key!=='default' && key!=='__proto__' && Object.hasOwn(names,key) &&
        !names[key].composes.length && names[key].name===pattern.replace('[local]',key),
        'BUILD','CSS Modules에서 내보낼 수 없는 클래스입니다.',{file,line,column});
      seen.add(key);
      return '.'+names[key].name;
    });
  }
  demand(seen.size && seen.size===Object.keys(names).length,'BUILD','내보낸 클래스와 선택자가 다릅니다.',{file});
  const css=sheet.toString();
  demand(Buffer.byteLength(css)<=available,'BUILD','CSS Modules 변환 뒤 전체 스타일이 1 MiB를 넘습니다.',{file});
  const classes=Object.fromEntries([...seen].sort().map(key=>[key,names[key].name]));
  const bindings=Object.entries(classes).map(([key,value],i)=>
    'const c'+i+'='+JSON.stringify(value)+';export {c'+i+' as '+JSON.stringify(key)+'};');
  const js=bindings.join('\n')+'\nexport default '+JSON.stringify(classes)+';';
  return {id,file,source:css,classes,js};
}
