"""AsyncAddFilter: ``add`` of the conformance vocabulary, as an async step (``"async": true``).

A coroutine ``call`` with literal settings, so that compiled code can await it. Its body is the
body of AddFilter, so the sync and the async step give the same output.
"""

import asyncio


class AsyncAddFilter:
    def __init__(self, key, by):
        self.key = key
        self.by = by

    async def call(self, payload):
        await asyncio.sleep(0)
        return payload.insert(self.key, payload.get(self.key, 0) + self.by)
