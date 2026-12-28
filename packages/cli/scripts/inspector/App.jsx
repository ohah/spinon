globalThis.spinonProbe = function spinonProbe(value) {
  const answer = value + 1;
  console.log('스피논 🚀', answer);
  return answer;
};
globalThis.spinonLoad = function spinonLoad() {
  let result = 0;
  const end = performance.now() + 350;
  while (performance.now() < end) result = (result + 1) % 65536;
  return result;
};

export default function App() {
  return <div className="page"><button onClick={() => globalThis.spinonProbe(41)}>검사</button></div>;
}
