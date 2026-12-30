import {lstatSync} from 'node:fs';
import MagicString from 'magic-string';
import {demand} from './common.mjs';
import {pngName,relativeStyle,styleFile} from './style-assets.mjs';

const local=new RegExp('^'+pngName+'$');
const field=(node,name)=>node?.type==='MemberExpression' && !node.computed && node.property.name===name;

function writeTarget(path){
  // 타입 단언을 거친 대입이나 구조 분해 왼쪽도 가져온 바인딩으로 바꿀 수 없다.
  while(['TSAsExpression','TSNonNullExpression','TSTypeAssertion','TSSatisfiesExpression']
    .includes(path.parent.type))path=path.parentPath;
  const owner=path.parent;
  if(owner.type==='ObjectProperty' && path.key==='value' && path.parentPath.parent.type==='ObjectPattern')return true;
  if(['ForInStatement','ForOfStatement','AssignmentExpression','AssignmentPattern'].includes(owner.type))return path.key==='left';
  return ['ArrayPattern','RestElement','UpdateExpression'].includes(owner.type) ||
    (owner.type==='UnaryExpression' && owner.operator==='delete');
}

// 문서 청크에서 전역 URL로 만든 고정 PNG 주소를 읽는 경우만 기본 가져오기로 바꾼다.
// URL 객체 자체나 앱이 정의한 이름은 그대로 둔다.
export function pngAddresses(root,file,source,record){
  let output;
  const bindings=new Map();
  function visit(path){
    const {node,scope,parent,parentPath}=path;
    if(node.callee.type!=='Identifier' || node.callee.name!=='URL' || scope.getBinding('URL') ||
        node.arguments.length!==2 || !field(parent,'href') || parent.object!==node)return;
    const [asset,base]=node.arguments;
    if(!field(base,'url') || base.object.type!=='MetaProperty' ||
        base.object.meta.name!=='import' || base.object.property.name!=='meta')return;
    const specifier=asset.type==='StringLiteral'?asset.value:
      asset.type==='TemplateLiteral' && !asset.expressions.length?asset.quasis[0].value.cooked:null;
    if(!specifier || /^(?:[a-z][\w+.-]*:|\/)/i.test(specifier) || !/\.png(?:[?#]|$)/i.test(specifier))return;
    const {line,column}=asset.loc.start;
    const site={file,line,column:column+1};
    demand(!writeTarget(parentPath),
      'BUILD','PNG 주소의 href는 읽기만 지원합니다.',site);
    const request=specifier.startsWith('.')?specifier:'./'+specifier;
    if(!bindings.has(request)){
      const name=local.test(specifier) && relativeStyle(file,specifier);
      let target;
      try{
        if(name)target=styleFile(root,name);
        if(target && !lstatSync(target).isFile())target=undefined;
      }catch{
        target=undefined;
      }
      demand(target,'BUILD','프로젝트 안의 로컬 PNG 주소와 파일을 확인하세요.',site);
      const id=scope.generateUid('spinonPng');
      bindings.set(request,{id,target});
      output??=new MagicString(source);
      output.append('\nimport '+id+' from '+JSON.stringify(request)+';');
    }
    const {id,target}=bindings.get(request);
    record(request,node,asset,{target,specifier});
    // return(new URL(...)).href에서 괄호를 지우면 return과 이름이 한 식별자가 된다.
    output.overwrite(parent.start,parent.end,'('+id+')');
  }
  function result(id){
    if(output)return {code:output.toString(),map:output.generateMap({source:id,includeContent:true,hires:true})};
  }
  return {visit,result};
}
