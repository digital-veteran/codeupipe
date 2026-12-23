# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Raised when a condition of a step contract is false."""

__all__ = ["StepContractError"]


class StepContractError(Exception):
    """A step was given data that it does not accept, or broke its promise.

    ``step`` is the label of the step, ``side`` is ``"requires"`` or
    ``"ensures"``, and ``condition`` names the Predicate that was false. The
    value is not in the error: it goes to logs, and the data can be private.
    """

    def __init__(self, step: str, side: str, condition: str):
        super().__init__(step, side, condition)
        self.step = step
        self.side = side
        self.condition = condition

    def __str__(self) -> str:
        return f"{self.step} {self.side} {self.condition}"
