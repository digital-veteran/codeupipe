"""AsyncFailTap: ``fail`` of the conformance vocabulary, as an async Tap (``"async": true``)."""

import asyncio


class AsyncFailTap:
    def __init__(self, message):
        self.message = message

    async def observe(self, payload):
        await asyncio.sleep(0)
        raise RuntimeError(self.message)
