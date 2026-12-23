# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""AwaitedHook: a Hook of the vocabulary as an async Hook (``"hooks": "async"`` in a case)."""

import asyncio


class AwaitedHook:
    def __init__(self, inner):
        self.inner = inner

    async def before(self, step, payload):
        await asyncio.sleep(0)
        self.inner.before(step, payload)

    async def after(self, step, payload):
        await asyncio.sleep(0)
        self.inner.after(step, payload)

    async def on_error(self, step, error, payload):
        await asyncio.sleep(0)
        self.inner.on_error(step, error, payload)
