# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""AwaitedTap: a Tap of the vocabulary as an async step (``"async": true`` in a case)."""

import asyncio


class AwaitedTap:
    def __init__(self, inner):
        self.inner = inner

    async def observe(self, payload):
        await asyncio.sleep(0)
        self.inner.observe(payload)
