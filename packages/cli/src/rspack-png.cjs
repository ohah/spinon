// 원본을 읽기 전에 두 번들러에 공통인 경로와 크기 검사를 수행한다.
module.exports.pitch=function() {
  return this.spinonPng(this.resourcePath+this.resourceQuery+this.resourceFragment);
};
