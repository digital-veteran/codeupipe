# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CUP-I010: nothing here is flagged but the line with the comment that allows it."""

from codeupipe import KeyPredicate, Pipeline
from elsewhere import REQUIRED, SHARED

REQUIRES = (KeyPredicate("price"),)
require = REQUIRES  # a name of the module, not of a step


class DiscountFilter:
    requires = REQUIRES
    ensures = SHARED
    required = ("name", "email")  # a setting: no Predicate
    required_keys = REQUIRED
    condition = KeyPredicate("price")

    def __init__(self, required, ensure):
        self.required = required
        self.ensure = ensure  # a setting: nothing shows a Predicate
        self.requires = (KeyPredicate("qty"),)

    def call(self, payload):
        require = (KeyPredicate("price"),)  # a local name
        return payload if require else payload


class AllowedFilter:
    require = REQUIRES  # cup: allow-unchecked-contract another tool reads it

    def call(self, payload):
        return payload


class RolePredicate:
    def __init__(self, requires):
        self.requires = requires  # a setting

    def test(self, payload):
        return True


order = Pipeline()
order.requires = REQUIRES
