# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""ForkFilter: a Filter of the conformance vocabulary (conformance/README.md)."""


class ForkFilter:
    def __init__(self, key, value, to):
        self.key = key
        self.value = value
        self.to = to

    def call(self, payload):
        forked = payload.copy()
        forked.insert(self.key, self.value)
        return payload.insert(self.to, forked.to_dict())
