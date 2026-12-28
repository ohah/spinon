#!/bin/sh
set -euC
out=$1
bundler=$2
mode=$3
bin=$4
here=$(cd "$(dirname "$0")" && pwd)
mkdir -m 700 "$out"
node "$here/project.mjs" "$out/app" "$mode"
node "$here/../../src/main.mjs" build --project "$out/app" --platform web --bundler "$bundler" --out "$out/web" --json >"$out/web.json"
node "$here/../gesture/web.mjs" "$out" "$bin" "$out/result"
