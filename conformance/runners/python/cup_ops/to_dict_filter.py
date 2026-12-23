# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""ToDictFilter: a Filter of the conformance vocabulary (conformance/README.md)."""


class ToDictFilter:
    def __init__(self, to):
        self.to = to

    def call(self, payload):
        return payload.insert(self.to, payload.to_dict())
