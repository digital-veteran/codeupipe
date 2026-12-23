# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""What a step requires and ensures, read once from the step."""

import inspect
from typing import Any, Callable, List, Optional, Tuple

from .key_predicate import KeyPredicate
from .step_contract_error import StepContractError

__all__ = ["StepContract", "read_contract"]


# cup: allow-plain a part of the Pipeline primitive: it reads one side of a contract
def _conditions(owner: Any, side: str) -> List[Tuple[str, Callable[[Any], bool], Any]]:
    """The conditions of one side: the name of each, its bound ``test``, and the Predicate."""
    given = getattr(owner, side, ())
    who = type(owner).__name__
    if not isinstance(given, (tuple, list)):
        raise TypeError(f"{who}.{side} is a tuple of Predicates. {given!r} is not one.")
    uses: dict = {}
    found = []
    for condition in given:
        test = getattr(condition, "test", None)
        if isinstance(condition, type) or not callable(test):
            raise TypeError(f"{who}.{side} takes Predicates, objects with test(payload). {condition!r} is not one.")
        if inspect.iscoroutinefunction(test):
            raise TypeError(f"{who}.{side} takes sync Predicates. The test of {type(condition).__name__} is async.")
        if isinstance(condition, KeyPredicate):
            name = str(condition)
        else:
            base = type(condition).__name__
            uses[base] = uses.get(base, 0) + 1
            name = base if uses[base] == 1 else f"{base}#{uses[base]}"
        found.append((name, test, condition))
    return found


# cup: allow-plain a part of the Pipeline primitive: it asks the conditions of a step
class StepContract:
    """The two sides of one contract. The first false condition stops the check."""

    __slots__ = ("requires", "ensures", "_given")

    def __init__(self, requires, ensures):
        # A check reads these two at each run, so they have only what it needs.
        self.requires = [(name, test) for name, test, _ in requires]
        self.ensures = [(name, test) for name, test, _ in ensures]
        self._given = {"requires": requires, "ensures": ensures}

    def named(self, side: str) -> List[Tuple[str, Any]]:
        """The name and the Predicate of each condition, for the compiler."""
        return [(name, condition) for name, _, condition in self._given[side]]

    def check_requires(self, label: str, payload: Any) -> None:
        for name, test in self.requires:
            if not test(payload):
                raise StepContractError(label, "requires", name)

    def check_ensures(self, label: str, payload: Any) -> None:
        for name, test in self.ensures:
            if not test(payload):
                raise StepContractError(label, "ensures", name)


# cup: allow-plain a part of the Pipeline primitive: it reads the contract of a step
def read_contract(owner: Any) -> Optional[StepContract]:
    """The contract of a step, or None when it declares nothing. A list with
    something that is not a sync Predicate is refused with a ``TypeError``."""
    requires, ensures = _conditions(owner, "requires"), _conditions(owner, "ensures")
    return StepContract(requires, ensures) if requires or ensures else None
