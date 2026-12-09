#!/usr/bin/env python3
"""Build the deterministic four-fit RuntimeSession sample from Chrome's oracle."""

from __future__ import annotations

import gzip
import hashlib
import itertools
import json
from pathlib import Path


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
SOURCE = HERE / "chrome157-four-fit-mixed-observation.ndjson.gz"
OUTPUT = HERE / "runtime-matrix-3840.ndjson.gz"
SOURCE_SHA256 = "b9a575b1ab672942f2a1e0a42e4dff69a377473d4deecb9c434d4b0af8b4d068"
CAPS = ("0px", "10px", "20%", "30px")
TAILS = (("min-content", "auto"), ("auto", "min-content"))


def swap_permutations(values: list[str], index: int = 0) -> list[tuple[str, ...]]:
    if index == len(values):
        return [tuple(values)]
    result = []
    for next_index in range(index, len(values)):
        values[index], values[next_index] = values[next_index], values[index]
        result.extend(swap_permutations(values, index + 1))
        values[index], values[next_index] = values[next_index], values[index]
    return result


def expected_track_list(
    positions: tuple[int, ...], caps: tuple[str, ...], tail: tuple[str, ...]
) -> str:
    tracks: list[str | None] = [None] * 6
    if len(positions) != len(caps):
        raise ValueError("fit positions and cap assignment lengths differ")
    for position, cap in zip(positions, caps):
        tracks[position - 1] = f"fit-content({cap})"
    tail_iter = iter(tail)
    return " ".join(track if track is not None else next(tail_iter) for track in tracks)


def selected_track_lists() -> list[dict[str, object]]:
    positions = list(itertools.combinations(range(1, 7), 4))
    cap_orders = swap_permutations(list(CAPS))
    assert len(positions) == 15 and len(cap_orders) == 24
    selected = []
    extra_caps = (3, 6, 9, 10, 13)
    for position_index, fit_positions in enumerate(positions):
        cap_rank = (7 * position_index) % 24
        tail_rank = position_index % 2
        selected.append(
            {
                "positionIndex": position_index,
                "fitPositions": list(fit_positions),
                "capRank": cap_rank,
                "tailRank": tail_rank,
                "trackList": expected_track_list(
                    fit_positions, cap_orders[cap_rank], TAILS[tail_rank]
                ),
            }
        )
        if position_index in (0, 3, 6, 9, 12):
            extra_cap_rank = extra_caps[(position_index // 3)]
            selected.append(
                {
                    "positionIndex": position_index,
                    "fitPositions": list(fit_positions),
                    "capRank": extra_cap_rank,
                    "tailRank": 1 - tail_rank,
                    "trackList": expected_track_list(
                        fit_positions,
                        cap_orders[extra_cap_rank],
                        TAILS[1 - tail_rank],
                    ),
                }
            )
    assert len(selected) == 20
    assert len({item["trackList"] for item in selected}) == 20
    return selected


def main() -> None:
    compressed = SOURCE.read_bytes()
    actual_sha = hashlib.sha256(compressed).hexdigest()
    if actual_sha != SOURCE_SHA256:
        raise SystemExit(f"Chrome source hash mismatch: {actual_sha}")

    with gzip.open(SOURCE, "rt", encoding="utf-8") as source:
        metadata = json.loads(next(source))
        records = [json.loads(line) for line in source]
    if metadata["sceneCount"] != 138_240 or len(records) != 138_240:
        raise SystemExit("Chrome oracle must contain 138,240 scenes")

    selection = selected_track_lists()
    selected_names = {item["trackList"] for item in selection}
    first_scene_index = {}
    for record in records:
        track_list = record["scene"]["trackList"]
        first_scene_index.setdefault(track_list, record["index"])
    selection.sort(key=lambda item: first_scene_index[item["trackList"]])
    sample_records = []
    for record in records:
        if record["scene"]["trackList"] in selected_names:
            sample_records.append({**record, "sampleIndex": len(sample_records)})
    if len(sample_records) != 3_840:
        raise SystemExit(f"expected 3,840 selected scenes, got {len(sample_records)}")

    metadata = {
        "record": "metadata",
        "schema": "spinon.c11-4.repeated-text-row-span-four-fit-mixed-runtime-sample/v1",
        "sceneCount": len(sample_records),
        "fullOracleSceneCount": 138_240,
        "selectedTrackListCount": len(selection),
        "fullOracleSha256": actual_sha,
        "trackListSelection": selection,
        "ordering": "original Chrome scene index; sampleIndex is contiguous",
    }
    lines = [json.dumps(metadata, separators=(",", ":"), ensure_ascii=False)]
    lines.extend(json.dumps(record, separators=(",", ":"), ensure_ascii=False) for record in sample_records)
    with OUTPUT.open("wb") as output:
        with gzip.GzipFile(filename="", fileobj=output, mode="wb", compresslevel=9, mtime=0) as encoder:
            encoder.write(("\n".join(lines) + "\n").encode("utf-8"))
    print(f"source_sha256={actual_sha}")
    print(f"selected_track_lists={len(selection)} scenes={len(sample_records)}")
    print(f"output={OUTPUT.name} bytes={OUTPUT.stat().st_size}")
    print(f"output_sha256={hashlib.sha256(OUTPUT.read_bytes()).hexdigest()}")


if __name__ == "__main__":
    main()
