# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CUP-W001 to CUP-W003: does each step get the keys that it requires?"""

from codeupipe import KeyPredicate, Payload, Pipeline
from codeupipe_lint.wiring.check_wiring_filter import CheckWiringFilter

from .shop import PRICE, QTY, HasOnPredicate, InnerPipeline, OrderPipeline, ReadTap, StepFilter

TEXT = KeyPredicate("qty", "string")


def check(pipeline):
    return CheckWiringFilter().call(Payload({"pipelines": [("shop:order", pipeline, ("shop.py", 1))], "findings": []}))


def found(pipeline):
    """The rule and the start of the message of each finding."""
    return [(one.rule, one.message.split(",")[0]) for one in check(pipeline).get("findings")]


def gated(predicate, step, *later):
    pipeline = OrderPipeline()
    pipeline.add_valve(predicate, step)
    for one in later:
        pipeline.add_filter(one)
    return pipeline


MISSING = ("CUP-W001", 'StepFilter requires "qty"')


def test_a_key_from_the_caller_or_an_earlier_step_is_given():
    assert found(OrderPipeline(StepFilter([PRICE], [QTY]), StepFilter([QTY, PRICE]))) == []


def test_a_key_that_nothing_gives_is_reported_once():
    assert found(OrderPipeline(StepFilter([QTY]), StepFilter([QTY]))) == [MISSING]


def test_a_key_that_comes_too_late_is_reported():
    assert found(OrderPipeline(StepFilter([QTY]), StepFilter([], [QTY]))) == [MISSING]


def test_a_key_of_another_type_is_reported():
    assert found(OrderPipeline(StepFilter([KeyPredicate("price", "string")]))) == [
        ("CUP-W002", 'StepFilter requires "price" as a string')]


def test_a_type_that_a_step_required_is_known_after_it():
    any_type = KeyPredicate("qty")
    assert found(OrderPipeline(StepFilter([], [any_type]), StepFilter([QTY]), StepFilter([TEXT]))) == [
        ("CUP-W002", 'StepFilter#3 requires "qty" as a string')]


def test_a_tap_that_fails_does_not_stop_the_run_so_its_type_is_not_known():
    pipeline = OrderPipeline(StepFilter([], [KeyPredicate("qty")]))
    pipeline.add_tap(ReadTap([QTY]))
    pipeline.add_filter(StepFilter([TEXT]))
    assert found(pipeline) == []


def test_the_keys_that_a_filter_in_a_valve_ensures_do_not_count():
    assert found(gated(HasOnPredicate(), StepFilter([], [QTY]), StepFilter([QTY]))) == [
        ("CUP-W001", 'StepFilter#2 requires "qty"')]


def test_a_filter_has_the_key_that_its_valve_asks_for_and_later_steps_do_not():
    assert found(gated(QTY, StepFilter([QTY]))) == []
    assert found(gated(QTY, StepFilter([QTY]), StepFilter([QTY]))) == [("CUP-W001", 'StepFilter#2 requires "qty"')]


def test_the_type_that_a_valve_asks_for_is_compared():
    assert found(gated(TEXT, StepFilter([QTY]))) == [("CUP-W002", 'StepFilter requires "qty" as a number')]


def test_a_predicate_of_your_own_in_a_valve_cannot_be_read():
    assert found(gated(HasOnPredicate(), StepFilter([QTY]))) == [MISSING]


def test_a_filter_in_a_valve_can_change_the_type_of_a_key_so_nothing_is_said():
    price_text = KeyPredicate("price", "string")
    assert found(gated(HasOnPredicate(), StepFilter([], [price_text]), StepFilter([price_text]))) == []


def nested(*steps, ensures=()):
    inner = InnerPipeline()
    inner.ensures = ensures
    for step in steps:
        inner.add_filter(step)
    return inner


def test_the_steps_of_a_nested_pipeline_are_followed():
    pipeline = OrderPipeline()
    pipeline.add_pipeline(nested(StepFilter([PRICE], [QTY])))
    pipeline.add_filter(StepFilter([QTY]))
    assert found(pipeline) == []


def test_what_a_pipeline_ensures_is_checked_also_in_a_nested_one():
    pipeline = OrderPipeline(StepFilter())
    pipeline.ensures = (QTY,)
    assert found(pipeline) == [("CUP-W001", 'OrderPipeline ensures "qty"')]
    outer = OrderPipeline()
    outer.add_pipeline(nested(StepFilter(), ensures=(QTY,)))
    assert found(outer) == [("CUP-W001", 'InnerPipeline ensures "qty"')]


def test_a_pipeline_with_no_requires_is_reported_as_not_checked():
    pipeline = Pipeline()
    pipeline.add_filter(StepFilter([QTY]))
    assert found(pipeline) == [("CUP-W003", "shop:order has no requires. Any key can then come from the caller")]


def test_the_conditions_that_cannot_be_read_are_counted():
    assert check(OrderPipeline(StepFilter([HasOnPredicate()], [HasOnPredicate()]))).get("unread") == 2
