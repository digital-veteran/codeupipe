# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Pipelines for the tests of the wiring linter. The line of each class is in the report."""

from codeupipe import KeyPredicate, Pipeline

QTY = KeyPredicate("qty", "number")
PRICE = KeyPredicate("price", "number")


class HasOnPredicate:
    def test(self, payload):
        return payload.has("on")


class StepFilter:
    def __init__(self, requires=(), ensures=()):
        self.requires = tuple(requires)
        self.ensures = tuple(ensures)

    def call(self, payload):
        return payload


class AllowedFilter(StepFilter):  # cup: allow-wiring a step with no contract writes qty
    pass


class ReadTap:
    def __init__(self, requires=()):
        self.requires = tuple(requires)

    def observe(self, payload):
        pass


class InnerPipeline(Pipeline):
    pass


class OrderPipeline(Pipeline):
    requires = (PRICE,)

    def __init__(self, *steps):
        super().__init__()
        for step in steps:
            self.add_filter(step)


class GoodPipeline(OrderPipeline):
    def __init__(self):
        super().__init__(StepFilter([PRICE], [QTY]), StepFilter([QTY]))


def broken():
    return OrderPipeline(StepFilter([QTY, HasOnPredicate()]))


def allowed():
    return OrderPipeline(AllowedFilter([QTY]))


def plain():
    return Pipeline()


def fails():
    raise RuntimeError("no database")


made = broken()


def bad_own():
    pipeline = Pipeline()
    pipeline.requires = (lambda payload: True,)
    return pipeline


def bad_nested():
    inner = InnerPipeline()
    inner.ensures = PRICE
    outer = OrderPipeline()
    outer.add_pipeline(inner)
    return outer
