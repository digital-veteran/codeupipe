# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Compiled code checks step contracts as the live run does. The shared rules are in
conformance/cases/contract.json; these are the shapes that a case cannot say."""

import random

import pytest

from codeupipe import Hook, KeyPredicate, Payload, Pipeline
from codeupipe.compile import UnsupportedFilterShape, build_export_pipeline_v2

from .fixtures import contract_steps as c
from .test_export_pipeline import _write_and_import

FORMS = [{}, {"lowering": "inline"}, {"observe": True}]
N = KeyPredicate("n", "number")


class SeenHook(Hook):
    def __init__(self):
        self.seen = []

    def before(self, step, payload):
        self.seen.append(("before", step, dict(as_dict(payload))))

    def after(self, step, payload):
        self.seen.append(("after", step, dict(as_dict(payload))))

    def on_error(self, step, error, payload):
        self.seen.append(("error", step, str(error), dict(as_dict(payload))))


def as_dict(payload):
    return payload if isinstance(payload, dict) else payload.to_dict()


def export(pipeline, options):
    return build_export_pipeline_v2(write=False).run(Payload({"pipeline": pipeline, **options})).get("files")


def outcome(run):
    try:
        return as_dict(run())
    except Exception as error:  # noqa: BLE001 — the error is what is compared
        return type(error).__name__, str(error)


def assert_same(make, inputs, options, tmp_path):
    """The compiled form gives the output or the error of the live run, and with ``observe`` its State and Hooks."""
    package = _write_and_import(export(make(), options), tmp_path)
    for data in inputs:
        live, hook = make(), SeenHook()
        if options.get("observe"):
            live.use_hook(hook)
            other, state = SeenHook(), {}
            got = outcome(lambda: package.run(dict(data), state=state, hooks=[other]))
        else:
            got = outcome(lambda: package.run(dict(data)))
        assert got == outcome(lambda: live.run(Payload(data))), data
        if options.get("observe"):
            assert other.seen == hook.seen, data
            assert state["executed"] == live.state.executed and state["skipped"] == live.state.skipped
            assert [(step, str(error)) for step, error in state["errors"]] == [
                (step, str(error)) for step, error in live.state.errors]


def pipeline_of(*steps):
    pipeline = Pipeline()
    for step in steps:
        pipeline.add_filter(step)
    return pipeline


@pytest.mark.parametrize("options", FORMS)
def test_a_condition_of_your_own_takes_the_names_of_its_module_with_it(options, tmp_path):
    def make():
        return pipeline_of(c.StepFilter("x", 1, requires=(c.CodePredicate("code"), c.BelowPredicate("n", 5)),
                                        ensures=(c.BelowPredicate("n", 4), c.StrictKeyPredicate("k"))))
    assert_same(make, [{"code": "AB1", "n": 3, "k": 7}, {"code": "ab1"}, {"code": "AB1", "n": 10}, {"code": "AB1", "n": 9},
                       {"code": "AB1", "n": 3, "k": 8}, {"code": "AB1", "n": None}, {}], options, tmp_path)


@pytest.mark.parametrize("options", FORMS)
def test_a_step_that_is_called_as_a_function_is_checked(options, tmp_path):
    assert_same(lambda: pipeline_of(c.EarlyReturnFilter((KeyPredicate("stop", "bool"),), (N,))),
                [{"stop": False}, {"stop": True}, {"stop": True, "n": 2}, {}], options, tmp_path)


@pytest.mark.parametrize("options", FORMS)
def test_contracts_of_pipelines_in_pipelines(options, tmp_path):
    def make():
        deep = c.DeepPipeline()
        deep.requires, deep.ensures = (KeyPredicate("a"),), (KeyPredicate("b", "number"),)
        deep.add_filter(c.StepFilter("z", 1))
        inner = c.InnerPipeline()
        inner.ensures = (KeyPredicate("c"),)
        inner.add_pipeline(deep)
        inner.add_tap(c.ReadTap((KeyPredicate("d"),)))
        outer = Pipeline()
        outer.requires, outer.ensures = (KeyPredicate("n"),), (KeyPredicate("e"),)
        outer.add_filter(c.StepFilter("first", 1))
        outer.add_pipeline(inner)
        return outer
    full = {"n": 1, "a": 1, "b": 1, "c": 1, "d": 1, "e": 1}
    assert_same(make, [full] + [{k: v for k, v in full.items() if k != gone} for gone in full], options, tmp_path)


@pytest.mark.parametrize("options", FORMS[:2])
def test_a_nested_pipeline_with_a_contract_and_no_steps(options, tmp_path):
    def make():
        inner = c.InnerPipeline()
        inner.requires = (N,)
        outer = Pipeline()
        outer.add_pipeline(inner)
        return outer
    assert_same(make, [{"n": 1}, {}], options, tmp_path)
    with pytest.raises(UnsupportedFilterShape, match="EmptyPipeline"):
        export(make(), {"observe": True})


@pytest.mark.parametrize("key", ['a"b', "a'b", "{key}", "data", "a\\n", "é", ""])
def test_any_text_can_be_a_key(key, tmp_path):
    assert_same(lambda: pipeline_of(c.StepFilter(requires=(KeyPredicate(key, "number"),))), [{key: 1}, {key: "1"}, {}],
                {}, tmp_path)


def random_pipeline(seed):
    """Steps, Valves, Taps and nested pipelines, each with conditions that often fail."""
    def build(rng, depth, cls=Pipeline):
        def conditions():
            return tuple(rng.choice([KeyPredicate(rng.choice("abc"), rng.choice([None, "number", "string", "null", "bool"])),
                                     c.BelowPredicate("b", rng.randint(0, 2))])
                         for _ in range(rng.choice([0, 0, 1, 2])))
        pipeline = cls()
        for _ in range(rng.randint(1, 4)):
            kind = rng.choice(["filter", "valve", "tap", "nested" if depth else "filter"])
            step = c.StepFilter(rng.choice("abc"), rng.choice([1, "x", None, True]), conditions(), conditions())
            if kind == "filter":
                pipeline.add_filter(step)
            elif kind == "valve":
                pipeline.add_valve(KeyPredicate(rng.choice("abc")), step)
            elif kind == "tap":
                pipeline.add_tap(c.ReadTap(conditions()))
            else:
                pipeline.add_pipeline(build(rng, depth - 1, c.InnerPipeline))
        if rng.random() < 0.3:
            pipeline.requires, pipeline.ensures = conditions(), conditions()
        return pipeline
    return build(random.Random(seed), 2)


@pytest.mark.parametrize("options", FORMS)
@pytest.mark.parametrize("seed", range(40))
def test_random_pipelines_give_the_same(seed, options, tmp_path):
    inputs = [{}, {"a": 1, "b": 1, "c": 1}, {"a": "x", "b": 0, "c": None}, {"a": True, "c": "x"}]
    assert_same(lambda: random_pipeline(seed), inputs, options, tmp_path)


def test_the_package_exports_its_own_error_and_has_no_framework_import(tmp_path):
    for options in FORMS:
        files = export(pipeline_of(c.StepFilter(requires=(N, c.CodePredicate("code")))), options)
        assert not [one["path"] for one in files if "codeupipe" in one["content"]]
    package = _write_and_import(files, tmp_path)
    with pytest.raises(package.StepContractError) as caught:
        package.run({})
    assert (caught.value.step, caught.value.side, caught.value.condition) == (
        "StepFilter", "requires", "KeyPredicate(n, number)")


def test_a_pipeline_with_no_contract_has_nothing_of_it():
    for options in FORMS:
        files = export(pipeline_of(c.StepFilter()), options)
        assert not [one for one in files if "ontract" in one["path"] or "ontract" in one["content"]]


def test_a_condition_that_cannot_be_compiled_is_refused_and_named():
    with pytest.raises(UnsupportedFilterShape, match="StepFilter requires HelperPredicate"):
        export(pipeline_of(c.StepFilter(requires=(c.HelperPredicate(),))), {})
