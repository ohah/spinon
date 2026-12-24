# Parley Engine 로컬 수정

Apache-2.0 또는 MIT 라이선스의 공개 `parley_engine` 0.12.0 소스를 vendoring했습니다. 루트 `Cargo.toml`의 `[patch.crates-io]`로 Parley가 이 사본을 쓰게 합니다.

- upstream: <https://github.com/linebender/parley>
- registry checksum: `b74c0d373e462e504ad4436710a39f099e18e848e1ee711f70cd2dcd5a69b290`
- 로컬 수정:
  - 글의 방향을 강제 줄바꿈마다 따로 계산합니다. 전에는 글 전체를 한 문단으로 봐서, 줄 끝의 문장 부호나 상자가 다음 줄의 글자 때문에 반대쪽에 놓였습니다. upstream이 0.13.0에서 고친 것과 같으며, `src/bidi.rs`를 0.13.0의 파일로 바꿨습니다. [방향이 섞인 글 비교](../../spec/internal/evidence/root-html-bidi-text/README.md)를 참고합니다.

Parley를 0.13.0 이상으로 올리면 이 사본과 `[patch.crates-io]`를 지웁니다. 0.13.0부터는 줄 안에 놓는 상자가 본문에 문자 하나를 차지하고, 0.14.0에서는 줄을 나눌 때 쓰는 `InlineBoxKind::CustomOutOfFlow`가 없어졌으므로 배치 코드도 함께 바꿔야 합니다.
