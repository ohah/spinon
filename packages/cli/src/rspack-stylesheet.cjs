// 클래스 바인딩은 JS로 내보내고 CSS 본문은 공통 그래프 판독기에 맡긴다.
module.exports.pitch=function(){
  return this.spinonStyle(this.resourcePath);
};
