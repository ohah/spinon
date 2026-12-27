#!/bin/sh
# 저장소 루트에서 새 분석 디렉터리를 지정한다.
set -eu
out="${1:?새 경로가 필요합니다}"
mkdir "$out"
cli=packages/cli/src/main.mjs
node "$cli" create "$out/app" > "$out/create.json"
cat > "$out/app/App.jsx" <<'JS'
import { useState } from 'react';
export default function App() {
  const [value, update] = useState(0);
  return <button onClick={async () => {
    const { next } = await import('./step.js');
    update(n => next(n));
  }}>{value}</button>;
}
JS
cat > "$out/app/step.js" <<'JS'
// 다음 값
export const next = n => n + 1;
JS
for tool in vite rspack; do
  for platform in android ios; do
    dir="$out/$tool-$platform"
    node "$cli" graph --project "$out/app" --platform "$platform" --bundler "$tool" \
      --app-id net.example.app --runtime-id runtime:test --out "$dir" --json > "$dir.json"
    python3 -I -S "$(dirname "$0")/verify.py" "$dir"
  done
done
