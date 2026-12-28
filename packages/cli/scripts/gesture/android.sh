#!/bin/sh
# 공용 빌드와 설치·정리 경로를 그대로 사용하고 시험용 검사 클래스만 분리한다.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$3
mkdir -m 700 "$work"
cp "$here/../android-link/check.sh" "$here/../android-link/AndroidManifest.xml" "$here/Inspector.java" "$work/"
exec /bin/sh "$work/check.sh" "$1" "$2" "$work/results" --button-name
