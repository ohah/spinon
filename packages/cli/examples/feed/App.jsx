import { useState } from 'react';
import icon from '../../../../assets/spinon-icon-192.png';

const notes = [
  { id: 'type', tag: '01   /   입력', title: '한글이 한 글자가 되기까지',
    body: 'ㅎ을 쓰고 ㅏ를 붙이면 하가 됩니다. 여기에 ㄴ을 더하면 한이 되죠. 검색창에서 한 글자씩 지워 보세요.' },
  { id: 'color', tag: '02   /   디자인', title: '밤에도 편안한 화면',
    body: '저녁에는 화면의 밝기를 조금 낮춰 보세요. 글자와 배경 사이에 충분한 대비를 유지하면 읽기가 편합니다.' },
  { id: 'space', tag: '03   /   레이아웃', title: '여백으로 묶는 문장',
    body: '관련 있는 내용은 가까이 두고 주제가 달라지면 한 줄을 비워 보세요. 선을 긋지 않아도 경계가 생깁니다.' },
];

export default function App() {
  const [query, setQuery] = useState('');
  const [current, open] = useState(null);
  const hits = notes.filter(note => note.title.includes(query.trim()));
  return <div className="page">
    <div className="brand">
      <img src={icon} alt="스피논" />
      <p className="title">작업 노트</p>
    </div>
    {current ? <div key="detail" className="card">
      <p className="tag">{current.tag}</p>
      <p className="headline">{current.title}</p>
      <p className="body">{current.body}</p>
      <button onClick={() => open(null)}>목록으로</button>
    </div> : <div key="feed">
      <input type="text" aria-label="제목 검색" placeholder="제목 검색" value={query}
        onChange={event => setQuery(event.target.value)} />
      <div className="tools">
        <p className="count">{'노트 ' + hits.length + '개'}</p>
        <button className="reset" disabled={!query} onClick={() => setQuery('')}>초기화</button>
      </div>
      {hits.map(note => <div key={note.id} className="card">
        <p className="tag">{note.tag}</p>
        <button onClick={() => open(note)}>{note.title}</button>
      </div>)}
      {!hits.length && <p className="empty">검색 결과가 없습니다.</p>}
    </div>}
  </div>;
}
