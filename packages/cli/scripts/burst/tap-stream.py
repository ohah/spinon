"""전용 iOS Simulator에 준비된 버튼 좌표만 순서대로 전달한다."""
import asyncio
import json
import logging
import sys
import time

from idb.common.hid import tap_to_events
from idb.common.types import DomainSocketAddress, HIDDelay
from idb.grpc.client import Client


async def events(points):
    for index, point in enumerate(points):
        if index:
            yield HIDDelay(duration=0.54 if index == 5 else 0.015)
        for event in tap_to_events(point[0], point[1], duration=0.016):
            yield event


async def main():
    socket, expected, batch, raw = sys.argv[1:]
    points = json.loads(raw)
    if batch not in ("ABCDE", "LBCDE+A", "B") or len(points) != len(batch.replace("+", "")):
        raise ValueError("연속 입력 조합이 잘못됐습니다")
    for point in points:
        if len(point) != 2 or not all(type(n) is int and 0 < n < 1024 for n in point):
            raise ValueError("버튼 좌표가 잘못됐습니다")
    address = DomainSocketAddress(path=socket)
    async with Client.build(address, logging.getLogger("taps"), exchange_metadata=False) as client:
        if client.companion.udid != expected:
            raise RuntimeError("연결한 시뮬레이터가 다릅니다")
        start = time.monotonic_ns()
        await client.hid(events(points))
        print((time.monotonic_ns() - start) // 1000000)


asyncio.run(main())
