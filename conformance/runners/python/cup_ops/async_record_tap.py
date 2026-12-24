"""AsyncRecordTap: ``record`` of the conformance vocabulary, as an async Tap (``"async": true``)."""

import asyncio

from conformance_sink import TAPS


class AsyncRecordTap:
    def __init__(self, key):
        self.key = key

    async def observe(self, payload):
        await asyncio.sleep(0)
        TAPS.append(payload.get(self.key))
