# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Step contracts, Python side. The shared rules are in conformance/cases/contract.json."""

import asyncio
import pickle

import pytest

from codeupipe import KeyPredicate, Payload, Pipeline, State, StepContractError
from codeupipe.compile import build_export_pipeline_v2

from tests.compile.test_export_pipeline import _write_and_import

N = KeyPredicate("n", "number")


class PlainFilter:
    def call(self, payload):
        return payload


class MarkFilter:
    def call(self, payload):
        return payload.insert("marked", True)


class NeedsFilter(PlainFilter):
    requires = (N,)


class PromisesFilter(PlainFilter):
    ensures = (N,)


class AsyncPromisesFilter:
    ensures = (N,)

    async def call(self, payload):
        return payload


class WatchTap:
    def observe(self, payload):
        pass


class AsyncWatchTap:
    requires = (N,)

    async def observe(self, payload):
        raise AssertionError("observe is not called when requires is false")


class AsyncTestPredicate:
    async def test(self, payload):
        return False


class InnerPipeline(Pipeline):
    pass


def pipeline_of(*filters):
    pipeline = Pipeline()
    for one in filters:
        pipeline.add_filter(one)
    return pipeline


def with_side(step, side, value):
    setattr(step, side, value)
    return step


def test_the_error_names_the_step_the_side_and_the_condition_and_not_the_value():
    with pytest.raises(StepContractError) as caught:
        pipeline_of(NeedsFilter()).run(Payload({"n": "secret"}))
    error = caught.value
    assert (error.step, error.side, error.condition) == ("NeedsFilter", "requires", "KeyPredicate(n, number)")
    assert str(error) == "NeedsFilter requires KeyPredicate(n, number)"
    assert str(pickle.loads(pickle.dumps(error))) == str(error)


def test_the_step_is_named_by_its_label():
    given = pipeline_of(PromisesFilter(), PromisesFilter())
    given._steps[0][1].ensures = ()  # the contract was read when the step was added: this changes nothing
    with pytest.raises(StepContractError, match="^PromisesFilter ensures"):
        given.run(Payload({}))
    with pytest.raises(StepContractError, match="^NeedsFilter#2 requires"):
        pipeline_of(with_side(NeedsFilter(), "requires", ()), NeedsFilter()).run(Payload({}))


@pytest.mark.parametrize("observed", [False, True])
def test_run_async_checks_an_async_filter_on_both_of_its_paths(observed):
    pipeline = pipeline_of(AsyncPromisesFilter())
    if observed:
        pipeline.observe(timing=True)
    state = State()
    with pytest.raises(StepContractError, match="AsyncPromisesFilter ensures"):
        asyncio.run(pipeline.run_async(Payload({}), state))
    assert state.executed == []
    assert asyncio.run(pipeline.run_async(Payload({"n": 1}))).get("n") == 1


def test_an_async_tap_is_a_tap_failure():
    pipeline = Pipeline()
    pipeline.add_tap(AsyncWatchTap())
    asyncio.run(pipeline.run_async(Payload({})))
    [(label, error)] = pipeline.state.errors
    assert label == "AsyncWatchTap" and isinstance(error, StepContractError)


def test_the_contract_of_a_pipeline_can_be_set_after_its_steps():
    pipeline = pipeline_of(PlainFilter())
    pipeline.run(Payload({}))
    pipeline.requires = [N]
    with pytest.raises(StepContractError, match="^Pipeline requires"):
        pipeline.run(Payload({}))


def test_a_failed_ensures_of_the_pipeline_does_not_time_the_last_step_again():
    pipeline = pipeline_of(PlainFilter())
    pipeline.ensures = (N,)
    pipeline.observe(timing=True)
    with pytest.raises(StepContractError):
        pipeline.run(Payload({}))
    assert pipeline.state.executed == ["PlainFilter"]
    assert list(pipeline.state.timings) == ["PlainFilter"]


@pytest.mark.parametrize("wrong", [N, "price", [KeyPredicate], [lambda payload: True], [AsyncTestPredicate()]])
def test_a_list_that_is_not_of_sync_predicates_is_refused_when_added(wrong):
    with pytest.raises(TypeError, match="PlainFilter.requires"):
        pipeline_of(with_side(PlainFilter(), "requires", wrong))
    with pytest.raises(TypeError, match="InnerPipeline.ensures"):
        Pipeline().add_pipeline(with_side(InnerPipeline(), "ensures", wrong))


def test_a_tap_with_ensures_is_refused():
    with pytest.raises(TypeError, match="A Tap has no ensures"):
        Pipeline().add_tap(with_side(WatchTap(), "ensures", (N,)))


def test_a_key_predicate_refuses_a_type_that_a_payload_does_not_have():
    with pytest.raises(ValueError, match="'int'"):
        KeyPredicate("n", "int")


@pytest.mark.parametrize("options", [{}, {"lowering": "inline"}, {"observe": True}])
@pytest.mark.parametrize("data", [{"n": 1}, {}, {"n": None}, {"n": True}])
def test_a_valve_with_a_key_predicate_compiles_and_gives_the_same(data, options, tmp_path):
    pipeline = Pipeline()
    pipeline.add_valve(N, MarkFilter())
    files = build_export_pipeline_v2(write=False).run(Payload({"pipeline": pipeline, **options})).get("files")
    expected = pipeline.run(Payload(data)).to_dict()
    assert _write_and_import(files, tmp_path).run(dict(data)) == expected
    assert ("marked" in expected) == (type(data.get("n")) is int)  # in Python, True == 1
