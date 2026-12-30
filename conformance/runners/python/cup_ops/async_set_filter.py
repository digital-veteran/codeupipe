"""AsyncSetFilter: ``set`` of the conformance vocabulary, as an async step (``"async": true``).

A coroutine ``call`` with literal settings, so that compiled code can await it.
"""

import asyncio


class AsyncSetFilter:
    def __init__(self, key, value):
        self.key = key
        self.value = value

    async def call(self, payload):
        await asyncio.sleep(0)
        return payload.insert(self.key, self.value)
