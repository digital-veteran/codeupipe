"""AwaitedFilter: a Filter of the vocabulary as an async step (``"async": true`` in a case)."""

import asyncio


class AwaitedFilter:
    def __init__(self, inner):
        self.inner = inner

    async def call(self, payload):
        await asyncio.sleep(0)
        return self.inner.call(payload)
