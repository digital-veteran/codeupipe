"""AsyncFailFilter: ``fail`` of the conformance vocabulary, as an async step (``"async": true``)."""

import asyncio


class AsyncFailFilter:
    def __init__(self, message):
        self.message = message

    async def call(self, payload):
        await asyncio.sleep(0)
        raise RuntimeError(self.message)
