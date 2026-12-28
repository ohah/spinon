import {useState} from 'react';

export default function App() {
  const [state,change] = useState(0);
  const wide = state % 2 === 1;
  const dir = state === 0 ? undefined : wide ? 'rtl' : 'ltr';
  return <div className="page">
    <p>글자 검사</p>
    <p className={wide ? 'wide' : 'narrow'}><span className="first">한글의표시</span>{' '}<span className="second">문단의길이</span></p>
    <p className="missing">Abc 한글 café 東京</p>
    <p>Abc 한글 café 東京</p>
    <p className="glyphs"><span>가</span><span>한</span><span>東</span><span>京</span></p>
    <p dir={dir}><span className="first">مرحبا</span>{' '}<span className="second">بكم</span></p>
    <div dir={dir}><p><span className="first">hello</span>{' '}<span className="second">world</span></p></div>
    <p className="emoji"><span className="first">글</span>😀<span className="second">a</span></p>
    <button onClick={() => change(v => v+1)}>{wide ? '줄이기' : '넓히기'}</button>
  </div>;
}
