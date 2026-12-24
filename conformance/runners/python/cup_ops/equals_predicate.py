# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""EqualsPredicate: a valve predicate, true when get(key) == value (conformance/README.md)."""


class EqualsPredicate:
    def __init__(self, key, value):
        self.key = key
        self.value = value

    def test(self, payload):
        return payload.get(self.key) == self.value
