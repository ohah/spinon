// 변환 전 실제 모듈 본문으로 동일한 실행 환경 검사를 수행한다.
module.exports = function checkSource(source) {
  const result = this.spinonInspect(source,this.resourcePath);
  if (result) return this.callback(null,result.code,JSON.parse(result.map.toString()));
  return source;
};
