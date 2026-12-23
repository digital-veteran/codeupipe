# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""FailPredicate: a condition of a step contract that raises (conformance/README.md)."""


class FailPredicate:
    def __init__(self, message):
        self.message = message

    def test(self, payload):
        raise ValueError(self.message)
