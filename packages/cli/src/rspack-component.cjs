// Rspack이 읽은 원본을 변환한 뒤 JS와 컴포넌트 원본 맵을 함께 넘긴다.
module.exports = function compile(source) {
  const done = this.async();
  this.spinonComponent(source,this.resourcePath)
    .then(({code,map})=>({code,map:JSON.parse(JSON.stringify(map))}))
    .then(({code,map})=>done(null,code,map),done);
};
