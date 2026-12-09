#!/usr/bin/env python3
"""Independently verify exact membership and order of the runtime scene sample."""

from __future__ import annotations

import gzip
import hashlib
import itertools
import json
from pathlib import Path


HERE = Path(__file__).resolve().parent
ORACLE = HERE / "chrome157-four-fit-mixed-observation.ndjson.gz"
SAMPLE = HERE / "runtime-matrix-3840.ndjson.gz"
ORACLE_SHA256 = "b9a575b1ab672942f2a1e0a42e4dff69a377473d4deecb9c434d4b0af8b4d068"
CAP_VALUES = ("0px", "10px", "20%", "30px")
TAIL_VALUES = (("min-content", "auto"), ("auto", "min-content"))


def recurse(values: list[str], cursor: int, output: list[tuple[str, ...]]) -> None:
    if cursor == len(values):
        output.append(tuple(values))
        return
    for target in range(cursor, len(values)):
        values[cursor], values[target] = values[target], values[cursor]
        recurse(values, cursor + 1, output)
        values[cursor], values[target] = values[target], values[cursor]


def render_tracks(positions: tuple[int, ...], caps: tuple[str, ...], tail: tuple[str, ...]) -> str:
    result = [None] * 6
    if len(positions) != len(caps):
        raise ValueError("fit positions and cap assignment lengths differ")
    for track_position, cap_value in zip(positions, caps):
        result[track_position - 1] = "fit-content(" + cap_value + ")"
    remaining = iter(tail)
    return " ".join(value if value is not None else next(remaining) for value in result)


def expected_contexts() -> list[str]:
    position_sets = list(itertools.combinations(range(1, 7), 4))
    permutations: list[tuple[str, ...]] = []
    recurse(list(CAP_VALUES), 0, permutations)
    additions = {0: 3, 3: 6, 6: 9, 9: 10, 12: 13}
    contexts = []
    for p, positions in enumerate(position_sets):
        main_rank = (7 * p) % 24
        main_tail = p % 2
        contexts.append(render_tracks(positions, permutations[main_rank], TAIL_VALUES[main_tail]))
        if p in additions:
            other_rank = additions[p]
            contexts.append(render_tracks(positions, permutations[other_rank], TAIL_VALUES[1 - main_tail]))
    return contexts


def load_lines(path: Path) -> list[dict[str, object]]:
    with gzip.open(path, "rt", encoding="utf-8") as stream:
        return [json.loads(line) for line in stream]


def main() -> None:
    oracle_hash = hashlib.sha256(ORACLE.read_bytes()).hexdigest()
    if oracle_hash != ORACLE_SHA256:
        raise SystemExit(f"oracle hash mismatch: {oracle_hash}")
    oracle = load_lines(ORACLE)
    sample = load_lines(SAMPLE)
    metadata, scenes = sample[0], sample[1:]
    selected_lists = expected_contexts()
    selected_set = set(selected_lists)
    original_order = []
    seen_lists = set()
    for record in oracle[1:]:
        track_list = record["scene"]["trackList"]
        if track_list in selected_set and track_list not in seen_lists:
            original_order.append(track_list)
            seen_lists.add(track_list)
    expected_lists = original_order
    if len(set(expected_lists)) != 20:
        raise SystemExit("selector does not yield 20 distinct track lists")
    if metadata.get("fullOracleSha256") != oracle_hash:
        raise SystemExit("sample metadata does not bind the source Chrome oracle")
    if metadata.get("sceneCount") != 3_840 or len(scenes) != 3_840:
        raise SystemExit(f"sample scene count mismatch: {len(scenes)}")
    if metadata.get("selectedTrackListCount") != 20:
        raise SystemExit("sample metadata track-list count mismatch")
    if [item.get("trackList") for item in metadata.get("trackListSelection", [])] != expected_lists:
        raise SystemExit("sample metadata selection differs from the deterministic selector")

    oracle_scenes = [entry for entry in oracle[1:] if entry["scene"]["trackList"] in selected_set]
    if len(oracle_scenes) != 3_840:
        raise SystemExit(f"oracle selected scene count mismatch: {len(oracle_scenes)}")
    if len(scenes) != len(oracle_scenes):
        raise SystemExit("sample/source lengths differ")
    for index, (actual, expected) in enumerate(zip(scenes, oracle_scenes)):
        if actual.get("sampleIndex") != index:
            raise SystemExit(f"sampleIndex mismatch at record {index}")
        if actual != {**expected, "sampleIndex": index}:
            raise SystemExit(f"sample scene differs from source oracle at record {index}")
        if index and scenes[index - 1]["index"] >= actual["index"]:
            raise SystemExit(f"source scene order regressed at sample record {index}")

    batches: dict[str, list[dict[str, object]]] = {}
    for record in scenes:
        batches.setdefault(record["scene"]["trackList"], []).append(record)
    if list(batches) != expected_lists:
        raise SystemExit("sample track-list order differs from selected context order")
    if any(len(batch) != 192 for batch in batches.values()):
        raise SystemExit("one or more selected track lists do not contain all 192 scenes")
    for track_list, batch in batches.items():
        scenes_by_topology = {}
        for record in batch:
            scene = record["scene"]
            scenes_by_topology.setdefault(scene["topology"], set()).add(scene["minimumMask"])
        expected = {
            "span2Six-forward": set(range(32)),
            "span2Six-reverse": set(range(32)),
            "span2Span3Six-forward": set(range(16)),
            "span2Span3Six-reverse": set(range(16)),
        }
        if scenes_by_topology != expected:
            raise SystemExit(f"{track_list}: incomplete masks or topology variants")
    positions = {tuple(record["scene"]["fitPositions"]) for record in scenes}
    tails = {tuple(record["scene"]["tail"]) for record in scenes}
    cap_orders = {tuple(record["scene"]["fitCaps"]) for record in scenes}
    if len(positions) != 15 or len(tails) != 2 or len(cap_orders) != 20:
        raise SystemExit("sample does not cover the specified fit positions, tails, and cap orders")
    print(json.dumps({
        "oracleSha256": oracle_hash,
        "selectedTrackLists": len(batches),
        "runtimeScenes": len(scenes),
        "fitPositionSets": len(positions),
        "selectedCapOrders": len(cap_orders),
        "tailOrders": len(tails),
        "firstOriginalSceneIndex": scenes[0]["index"],
        "lastOriginalSceneIndex": scenes[-1]["index"],
        "sampleSha256": hashlib.sha256(SAMPLE.read_bytes()).hexdigest(),
    }, indent=2))


if __name__ == "__main__":
    main()
