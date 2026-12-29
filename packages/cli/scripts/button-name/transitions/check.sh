#!/bin/sh
# 같은 계측 패키지의 설치와 정리를 재사용한다. 별도 진단 코드는 전용 출력 안에서만 사용한다.
set -eu
test "$#" = 3
dir=$(cd "$(dirname "$0")" && pwd)
mkdir -m 700 "$3"
cp "$dir/../../android-link/check.sh" "$dir/../../android-link/AndroidManifest.xml" "$3/"
cp "$dir/Inspector.java" "$3/"
sh "$3/check.sh" "$1" "$2" "$3/probe" --button-name
