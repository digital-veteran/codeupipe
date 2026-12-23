# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CUP-I010: each marked line is a step contract that no run checks."""

import conditions
from codeupipe import Hook, KeyPredicate, Pipeline
from elsewhere import SHARED

PRICE = (KeyPredicate("price"),)
MORE = PRICE + (conditions.AtLeastPredicate("price", 0),)


class DiscountFilter:
    require = (KeyPredicate("price"),)  # expect: CUP-I010
    ensure = MORE  # expect: CUP-I010

    def __init__(self, key):
        self.required = [KeyPredicate(key)]  # expect: CUP-I010
        self._requires = (conditions.HasPredicate(key),)  # expect: CUP-I010

    def call(self, payload):
        return payload


class AuditTap:
    require = SHARED  # expect: CUP-I010
    Requires: tuple = PRICE  # expect: CUP-I010

    def observe(self, payload):
        pass


class OrderPipeline(Pipeline):
    ensurse = PRICE  # expect: CUP-I010


class BulkPredicate:
    requires = PRICE  # expect: CUP-I010

    def test(self, payload):
        return True


class WatchHook(Hook):
    def __init__(self):
        self.ensures = PRICE  # expect: CUP-I010


order = OrderPipeline()
order.requirements = PRICE  # expect: CUP-I010
