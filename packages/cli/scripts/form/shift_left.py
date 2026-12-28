"""지정한 시뮬레이터의 한 키 조합만 idb에 전달한다."""
import asyncio
import logging
import sys

from idb.common.hid import key_press_shifted_to_events
from idb.common.types import DomainSocketAddress
from idb.grpc.client import Client


async def events():
    for event in key_press_shifted_to_events(80):
        yield event


async def main():
    address = DomainSocketAddress(path=sys.argv[1])
    async with Client.build(address, logging.getLogger("selection"), exchange_metadata=False) as client:
        if client.companion.udid != sys.argv[2]:
            raise RuntimeError("연결한 Simulator가 다릅니다")
        await client.hid(events())


asyncio.run(main())
