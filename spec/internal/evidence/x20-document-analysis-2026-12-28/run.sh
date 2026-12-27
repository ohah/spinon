#!/bin/sh
# 저장소 루트에서 새 경로를 인자로 실행한다.
set -eu
dest=${1:?새 경로가 필요합니다}
mkdir "$dest"
for bundler in vite rspack; do
  for platform in web android ios; do
    name="$bundler-$platform"
    node packages/cli/src/main.mjs analyze --project packages/cli/examples/feed \
      --platform "$platform" --bundler "$bundler" --out "$dest/$name" --json >"$dest/$name.json"
  done
done
python3 -I -S "$(dirname "$0")/verify.py" "$dest"
