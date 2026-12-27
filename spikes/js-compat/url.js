(() => {
  'use strict';
  const values = [];
  const add = (...x) => values.push(x);
  const error = f => { try { f(); } catch (e) { return e.name; } return 'none'; };
  const inspect = u => [u.href,u.origin,u.protocol,u.username,u.password,u.host,u.hostname,
                         u.port,u.pathname,u.search,u.hash,String(u),u.toJSON(),[...u.searchParams]];
  const base = 'https://a:b@example.COM:443/one/two?x=1#z';
  for (const args of [
    [base], ['../세 경로?q=한 글&foo=1&foo=2#체크',base],['.',base],['',base],
    ['//테스트.한국:8080/a',base], ['?a=%FF&b=+%2B',base],['#',base], ['http://127.1:80/'],
    ['https://[2001:0db8::1]:443/a/../b'], ['file:///a/b/../c'], ['mailto:user@example.com?subject=a'],
    ['data:text/plain,hello'], ['blob:https://example.org/id'], ['https://example.org/?#'],
    ['https://example.org/\ud800'], ['?q=\0',base],['  HTTPS://eXaMpLe.com /  '],
    ['xx'], ['/', 'bad'], [base, 'bad'], ['https://[bad]'],['https://foo:65536'],
    ['sub','mailto:user@example.org'], ['A',new URL(base)]
  ]) {
    const u = URL.parse(...args);
    add('parse',URL.canParse(...args), u && inspect(u), error(() => new URL(...args)));
  }
  const u = new URL(base), params = u.searchParams;
  for (const [name,value] of [
    ['username','한:@ /'], ['password','a b:c'], ['protocol','http:'], ['port','8080'],
    ['hostname','예시.한국'], ['host','[::1]:3000'], ['port','70000'], ['port','123abc'],
    ['pathname','x/../y #?'], ['search','?x=22&x=33&&y&%20=a+b'], ['hash','## 2'],
    ['protocol','mailto:'], ['hostname','bad host'], ['href','/relative'],
    ['href','https://foo:443/changed?k=%7e%20&k=~#test'],['search','?'], ['hash','']
  ]) add('set', name, error(() => {u[name]=value;}), inspect(u), u.searchParams === params, [...params]);
  u.search='?a=b%20~&b=1&b=2&b=1';
  const copy = new URLSearchParams(params);
  params.sort(); add('sort',u.href,params.size);
  params.append('b','3'); add('append',u.href,params.getAll('b'),params.has('b','2'));
  params.delete('b','1'); add('del',u.href,params.has('b','1'),params.get('z'));
  params.set('b','2'); add('set',u.href,[...params]);
  params.delete('a');params.delete('b',undefined);add('empty',u.href,params.size,String(copy));
  for (const init of ['?a&a=1&a=&=3&&=','??x=z','x=%E0%A4&u=%2b+%&k=%ZZ','🧡=한 글&~!*()=%00',
                      {a:1,b:null,'한':'\ud800'},[['b',2],['a',true],['a',0]],null,undefined]) {
    const p = new URLSearchParams(init);
    add('params',p.size,p.toString(),[...p.keys()],[...p.values()],[...p.entries()]);
  }
  const mutable = new URLSearchParams('x=1&y=2&z=3');
  const seen=[], receiver={};
  mutable.forEach(function(v,k,self) {
    seen.push([v,k,this === receiver,self === mutable]);
    if (k==='x') { mutable.delete('x'); mutable.append('new','4'); }
  },receiver);
  add('live',seen,[...mutable]);
  const sorted = new URLSearchParams('🧡=1&b=2&￿=3&b=4&a=5');
  sorted.sort();add('order',[...sorted]);
  const cursor = params.entries();
  u.href='https://example.org/?first=1&second=2';const first=cursor.next(),second=cursor.next();add('iterator',first.value,first.done,second.value,second.done);
  add('fail',error(()=>new URL()),error(()=>URL.parse()),error(()=>URL.canParse(Symbol())),
      error(()=>new URLSearchParams([['one']])),error(()=>new URLSearchParams([['a','b','c']])),
      error(()=>params.append('a')),error(()=>params.get()),error(()=>params.has()),
      error(()=>URLSearchParams.prototype.get.call({},'x')),error(()=>URL.prototype.toString.call({})));
  globalThis.urlCheck=JSON.stringify(values);
})();
