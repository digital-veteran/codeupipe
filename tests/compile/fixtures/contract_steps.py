# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Fixture: steps with step contracts, and conditions that need names of their module."""

import re

from codeupipe import KeyPredicate, Payload, Pipeline

_CODE = re.compile(r"[A-Z]{2}\d+")
data = ("A1", "B2")  # the name that compiled code gives to its dict


def _limit(value):
    return value * 2


class CodePredicate:
    """Reads a constant, an import and a setting."""

    def __init__(self, key):
        self.key = key

    def test(self, order: Payload) -> bool:
        return _CODE.fullmatch(order.get(self.key, "")) is not None


class BelowPredicate:
    def __init__(self, key, value):
        self.key = key
        self.value = value

    def test(self, payload):
        number = payload.get(self.key, 0)
        if number is None:
            raise ValueError("no number")
        return number < _limit(self.value)


class HelperPredicate:
    """It cannot be compiled: it calls a method of its own."""

    def test(self, payload):
        return self.helper(payload)

    def helper(self, payload):
        return payload.has("n")


class StrictKeyPredicate(KeyPredicate):
    """A subclass has a test of its own, so it is not compiled as a KeyPredicate."""

    def test(self, payload):
        return payload.get(self.key) == 7


class StepFilter:
    def __init__(self, key="n", value=None, requires=(), ensures=()):
        self.key = key
        self.value = value
        self.requires = requires
        self.ensures = ensures

    def call(self, payload):
        return payload.insert(self.key, self.value)


class EarlyReturnFilter:
    """Two returns, so the inline layout calls it as a function."""

    def __init__(self, requires=(), ensures=()):
        self.requires = requires
        self.ensures = ensures

    def call(self, payload):
        if payload.get("stop"):
            return payload
        return payload.insert("n", 1)


class ReadTap:
    def __init__(self, requires=()):
        self.requires = requires

    def observe(self, payload):
        payload.to_dict()


class InnerPipeline(Pipeline):
    pass


class DeepPipeline(Pipeline):
    pass
