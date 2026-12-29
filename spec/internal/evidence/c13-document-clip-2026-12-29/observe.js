(() => {
  document.open();
  document.write('<!doctype html><style>body{margin:0}#page{width:60px;height:50px;overflow:auto;scrollbar-width:none}#box{width:40px;height:32px;border:4px solid black}#item{background:red;width:100px;height:80px;flex:none}</style><div id="page"><div id="box"><div id="item"></div></div></div>');
  document.close();
  const [page,box,item] = ['page','box','item'].map(id => document.getElementById(id));
  const points=[[3,8],[4,4],[43,35],[44,8],[8,36],[48,42]];
  const rows=[];
  for(const display of ['block','flex','grid']){
    for(const overflow of ['clip','clip visible','visible clip','visible','hidden','clip auto','scroll clip']){
      box.style.cssText='display:'+display+';overflow:'+overflow+';scrollbar-width:none';
      box.scrollTo(0,0);
      const style=getComputedStyle(box);
      const hits=points.map(([x,y])=>document.elementFromPoint(x,y)===item);
      const outer=[page.scrollWidth-page.clientWidth,page.scrollHeight-page.clientHeight];
      box.scrollTo(200,200);
      rows.push({display,overflow,axes:[style.overflowX,style.overflowY],hits,outer,offset:[box.scrollLeft,box.scrollTop]});
    }
  }
  return {browser:navigator.userAgent,points,rows};
})()
