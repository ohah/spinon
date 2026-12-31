// OTA v1 매니페스트와 앱 설정의 숫자 필드는 u64 또는 u8이다.
// JSON.parse가 버리는 중복 이름과 숫자 표기는 문법 검사를 통과한 원문에서 대조한다.
const maxU64='18446744073709551615';

export function parseOtaJson(raw){
  // BOM을 제거하지 않아 선두 BOM도 JSON 문법 오류로 처리된다.
  return parseOtaText(new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(raw));
}

export function parseOtaText(text){
  const result=JSON.parse(text);
  const scopes=[];
  for(let i=0;i<text.length;){
    const start=i;
    const c=text[i++];
    if(c==='{' || c==='['){
      // Rust 발행기에서 사용하는 serde_json 기본 깊이 제한을 따른다.
      if(scopes.length>=127)throw new SyntaxError('JSON 중첩 한도 초과');
      scopes.push(c==='{'?new Set():null);
    }else if(c==='}' || c===']'){
      scopes.pop();
    }else if(c==='"'){
      // 이스케이프한 따옴표와 역슬래시를 건너뛴다. 키는 디코딩한 값으로 비교한다.
      while(i<text.length && text[i]!=='"')i+=text[i]==='\\'?2:1;
      i++;
      const value=JSON.parse(text.slice(start,i));
      if(!value.isWellFormed())throw new SyntaxError('유니코드 문자열 오류');
      while(i<text.length && /\s/.test(text[i]))i++;
      if(text[i]!==':')continue;
      const keys=scopes.at(-1);
      if(keys.has(value))throw new SyntaxError('중복된 필드 이름');
      keys.add(value);
    }else if(c==='-' || (c>='0' && c<='9')){
      while(text[i]>='0' && text[i]<='9')i++;
      const n=text.slice(start,i);
      if(c==='-' || text[i]==='.' || text[i]==='e' || text[i]==='E' ||
         n.length>maxU64.length || (n.length===maxU64.length && n>maxU64)){
        throw new SyntaxError('부호 없는 정수 표기 오류');
      }
    }
  }
  return result;
}
