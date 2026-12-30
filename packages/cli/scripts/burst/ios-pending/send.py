"""수집한 버튼 중앙에서 전용 Simulator에만 탭과 연속 동작을 보낸다."""
import asyncio
import json
import logging
import sys

from idb.common.hid import swipe_to_events, tap_to_events
from idb.common.types import DomainSocketAddress, HIDDelay
from idb.grpc.client import Client


async def deliver(action, points):
    for index, (x, y) in enumerate(points):
        if index:
            yield HIDDelay(duration=0.015)
        if action == "swipe" and index == 2:
            stream = swipe_to_events((x, y), (x, y - 90), duration=0.055, delta=18)
        else:
            duration = 0.21 if action == "hold" and index == 2 else 0.016
            stream = tap_to_events(x, y, duration=duration)
        for event in stream:
            yield event


async def main():
    socket, expected, action, raw = sys.argv[1:]
    points = json.loads(raw)
    counts = {"plain": 2, "duplicates": 4, "hold": 3, "swipe": 3, "fresh": 1}
    if len(points) != counts[action]:
        raise ValueError("입력 개수를 확인하세요")
    for x, y in points:
        if not (type(x) is int and type(y) is int and 0 < x < 402 and 90 < y < 874):
            raise ValueError("버튼 좌표를 확인하세요")
    async with Client.build(DomainSocketAddress(path=socket), logging.getLogger("pending"),
                            exchange_metadata=False) as client:
        if client.companion.udid != expected:
            raise RuntimeError("연결한 시뮬레이터가 다릅니다")
        await client.hid(deliver(action, points))


asyncio.run(main())
