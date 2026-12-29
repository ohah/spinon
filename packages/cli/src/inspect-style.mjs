import keywords from './inspect-keywords.json' with {type:'json'};

// 저장한 장면에 있는 계산값과 사용 상자만 읽는다. 화면 범위는 배율과 잘림이 달라 쓰지 않는다.
const sides=['top','right','bottom','left'];
const length=value=>Number(value.toPrecision(6))+'px';
function color([r,g,b,a]){
  const rgb=[r,g,b].map(c=>Math.round(255*c)).join(', ');
  return a===1?'rgb('+rgb+')':'rgba('+rgb+', '+Number(a.toFixed(3))+')';
}
function edges(css,key,values){
  const suffix=key==='border'?'-width':'';
  const tokens=values.map(length);
  for(const [i,side] of sides.entries())css[key+'-'+side+suffix]=tokens[i];
  css[key+suffix]=shorthand(tokens);
}
function shorthand(tokens){
  const [t,r,b,l]=tokens;
  const count=l!==r?4:t!==b?3:t!==r?2:1;
  return tokens.slice(0,count).join(' ');
}

export function resolvedStyle({computed,boxModel,background},styleCodes){
  if(!computed)return null;
  const css={};
  for(const key of ['display','boxSizing','position','visibility','overflowX','overflowY','pointerEvents','zIndex']){
    const value=computed[key];
    if(value!=null)css[key.replace(/[A-Z]/g,c=>'-'+c.toLowerCase())]=String(value);
  }
  const {overflowX:x,overflowY:y,opacity}=computed;
  if(x&&y)css.overflow=x===y?x:x+' '+y;
  if(opacity!=null)css.opacity=String(Number(opacity.toPrecision(6)));
  css['font-size']=length(computed.fontSize);
  if(computed.color)css.color=color(computed.color);
  if(background)css['background-color']=color(background);
  if(boxModel){
    for(const name of ['margin','padding','border'])edges(css,name,boxModel[name]);
    const size=computed.boxSizing==='border-box'?boxModel.borderSize:
      computed.boxSizing==='content-box'?boxModel.contentSize:null;
    if(size?.every(Number.isFinite)){
      css.width=length(size[0]);
      css.height=length(size[1]);
    }
  }
  if(styleCodes){
    keywords.forEach(([name,choices],i)=>{
      if(styleCodes[i]!=null)css[name]=choices[styleCodes[i]];
    });
    const weight=styleCodes.at(-1);
    if(weight!=null)css['font-weight']=String(weight);
    const edges=sides.map(side=>css['border-'+side+'-style']);
    if(edges.every(Boolean))css['border-style']=shorthand(edges);
  }
  return css;
}
