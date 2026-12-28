import { root, useState } from '@lynx-js/react';
import './lynx.css';

function Label({ value }) {
  return <text className="line" flatten={false} accessibility-element={true} accessibility-label={value}
    accessibility-traits="text">{value}</text>;
}

function Button({ name, action }) {
  return <view className="button" bindtap={action} flatten={false}
    accessibility-element={true} accessibility-enable-tap={true} accessibility-label={name} accessibility-traits="button" accessibility-role-description="button">
    <text className="title" accessibility-element={false}>{name}</text>
  </view>;
}

function Counter() {
  const [count, setCount] = useState(0);
  return <view className="page">
    <Label value={'Count ' + count} />
    <view className="row">
      <Button name="Add" action={() => setCount(n => Math.min(n + 1, 3))} />
      <Button name="Remove" action={() => setCount(n => Math.max(n - 1, 0))} />
    </view>
    {[1, 2, 3].slice(0, count).map(n => <Label value={'Item ' + n} key={n} />)}
  </view>;
}

root.render(<Counter />);
