R"SPINONJS(
// 바이너리 본문은 디코딩하지 않는다. CRLF와 경계 및 끝 표식까지 맞을 때만 분리한다.
function multipartBoundary(contentType) {
  const param = /;\s*boundary\s*=\s*(?:"([^"]*)"|([^;\s]+))/i.exec(contentType);
  const boundary = param?.[1] ?? param?.[2];
  if (!boundary || boundary.length > 70 || /[^\x20-\x7e]/.test(boundary)) fail();
  return boundary;
}
function readMultipart(bytes,boundary) {
  const first = encode.encode('--'+boundary), delimiter = encode.encode('\r\n--'+boundary);
  const crlf = [13,10], last = [45,45], separator = [13,10,13,10];
  const decode = new Decoder('utf-8',{ignoreBOM:true});
  function matches(position,part) {
    if (position + part.length > bytes.length) return false;
    for (let i=0; i<part.length; ++i) if (bytes[position+i] !== part[i]) return false;
    return true;
  }
  function find(position,part,marker) {
    for (let p=position; p<=bytes.length-part.length;) {
      p = bytes.indexOf(part[0],p);
      if (p < 0) break;
      const next = p + part.length;
      if (matches(p,part) && (!marker || matches(next,crlf) || matches(next,last))) return p;
      p++;
    }
    fail();
  }
  if (!matches(0,first)) fail();
  const result = new FormData();
  let position = first.length;
  while (!matches(position,last)) {
    if (!matches(position,crlf)) fail();
    position += crlf.length;
    const end = find(position,separator,false);
    const lines = decode.decode(bytes.subarray(position,end)).split('\r\n');
    let disposition, type;
    for (const line of lines) {
      const colon = line.indexOf(':');
      if (colon <= 0) fail();
      const name = token(line.slice(0,colon)).toLowerCase();
      const value = line.slice(colon+1).trim();
      if (/[\0\r\n]/.test(value)) fail();
      if (name === 'content-disposition') {
        if (disposition !== undefined) fail();
        disposition = value;
      } else if (name === 'content-type') type = value;
    }
    if (!disposition || !/^form-data\s*;/i.test(disposition)) fail();
    const name = /;\s*name="([^"]*)"/i.exec(disposition)?.[1];
    const filename = /;\s*filename="([^"]*)"/i.exec(disposition)?.[1];
    if (name === undefined) fail();
    const start = end + separator.length;
    const stop = find(start,delimiter,true);
    const data = bytes.subarray(start,stop);
    const value = filename === undefined ? decode.decode(data)
      : new File([data],filename,{type:type ?? 'application/octet-stream'});
    form(result).list.push([name,value]);
    position = stop + delimiter.length;
  }
  position += last.length;
  if (position !== bytes.length && !matches(position,crlf)) fail();
  return result;
}
)SPINONJS"
