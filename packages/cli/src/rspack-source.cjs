// 변환 전 실제 모듈 본문으로 동일한 실행 환경 검사를 수행한다.
module.exports = function checkSource(source) {
  this.spinonInspect(source,this.resourcePath);
  return source;
};
