"""Static export must refuse, loudly, every shape it cannot reproduce.

Each shape here used to export "successfully" and then behave differently
from the dynamic runtime: Hooks vanished, async steps became broken code,
``payload.trace_id`` became ``data.trace_id`` on a dict, and resilience
wrappers died on an unrelated AttributeError. The contract is in
docs/compile.md: anything that exports behaves the same, and anything
that cannot is refused at export time with the step named.
"""

import asyncio
import importlib
import itertools
import os
import sys
import tempfile

import pytest

from codeupipe import Hook, Payload, Pipeline
from codeupipe.compile import build_export_pipeline_v2
from codeupipe.compile.errors import UnsupportedFilterShape
from codeupipe.core.valve import Valve

LOWERINGS = ["steps", "inline"]
_NUMBER = itertools.count()


class _Add:
    def call(self, payload):
        return payload.insert("n", payload.get("n", 0) + 1)


class _AsyncAwaits:
    async def call(self, payload):
        await asyncio.sleep(0)
        return payload.insert("n", 1)


class _AsyncNoAwait:
    async def call(self, payload):
        return payload.insert("n", 1)


class _Tap:
    def observe(self, payload):
        pass


class _AsyncTap:
    async def observe(self, payload):
        await asyncio.sleep(0)


class _ReadsTrace:
    def call(self, payload):
        return payload.insert("trace", payload.trace_id)


class _ReadsLineage:
    def call(self, payload):
        return payload.insert("hops", len(payload.lineage))


class _SetsTrace:
    def call(self, payload):
        return payload.with_trace("t-1")


class _Hook(Hook):
    pass


class _Always:

    def test(self, payload):
        return True


class _AsyncPredicate:
    async def test(self, payload):
        return True


def _export(pipeline, lowering):
    return build_export_pipeline_v2(write=False).run(
        Payload({"pipeline": pipeline, "pattern": "flat", "lowering": lowering}))


def _refused(pipeline, lowering):
    with pytest.raises(UnsupportedFilterShape) as info:
        _export(pipeline, lowering)
    return str(info.value)


class SubPipeline(Pipeline):
    """A named pipeline type, so it can be nested."""


def _one(step, kind=Pipeline):
    p = kind()
    p.add_filter(step)
    return p


def _valve(predicate, filter_):
    p = Pipeline()
    p.add_valve(predicate, filter_)
    return p


@pytest.mark.parametrize("lowering", LOWERINGS)
class TestHooksAreRefused:
    def test_hook_on_the_exported_pipeline(self, lowering):
        p = _one(_Add())
        p.use_hook(_Hook())
        assert "Hook" in _refused(p, lowering)

    def test_hook_on_a_nested_pipeline(self, lowering):
        inner = _one(_Add(), SubPipeline)
        inner.use_hook(_Hook())
        outer = Pipeline()
        outer.add_pipeline(inner)
        assert "SubPipeline" in _refused(outer, lowering)


@pytest.mark.parametrize("lowering", LOWERINGS)
class TestAsyncStepsAreRefused:
    """Static ``run`` is sync, like the dynamic ``run``, which raises
    AsyncStepInSyncRun on the same pipelines."""

    def test_async_filter_that_awaits(self, lowering):
        assert "_AsyncAwaits" in _refused(_one(_AsyncAwaits()), lowering)

    def test_async_filter_without_await(self, lowering):
        assert "_AsyncNoAwait" in _refused(_one(_AsyncNoAwait()), lowering)

    def test_async_tap(self, lowering):
        p = _one(_Add())
        p.add_tap(_AsyncTap())
        assert "_AsyncTap" in _refused(p, lowering)

    def test_valve_around_an_async_filter(self, lowering):
        assert "_AsyncAwaits" in _refused(_valve(_Always(), _AsyncAwaits()), lowering)

    def test_valve_with_an_async_predicate(self, lowering):
        """``add_valve`` refuses one, and so does the compiler, for a pipeline that got one in another way."""
        with pytest.raises(TypeError, match="_AsyncPredicate is async"):
            _valve(_AsyncPredicate(), _Add())
        p = _valve(_Always(), _Add())
        p._steps = [("_Add", Valve(_Add(), _AsyncPredicate()), "valve")]
        assert "predicate" in _refused(p, lowering)

    def test_dynamic_run_refuses_the_same_pipeline(self, lowering):
        from codeupipe.core import AsyncStepInSyncRun

        with pytest.raises(AsyncStepInSyncRun):
            _one(_AsyncAwaits()).run(Payload({}))


async def _later():
    return False


class _GivesACoroutine:
    def test(self, payload):
        return _later()


class _GivesItInOneBranch:
    def test(self, payload):
        if payload.get("n") == 1:
            return _later()
        return payload.get("n") is not None and _later()


def _compiled(pipeline, lowering, **options):
    """The exported package, as a module: its run is what a program calls."""
    package = options.pop("package")
    with tempfile.TemporaryDirectory() as folder:
        build_export_pipeline_v2().run(Payload({"pipeline": pipeline, "pattern": "flat", "lowering": lowering,
                                                "output_dir": folder, **options}))
        os.rename(f"{folder}/src/steps", f"{folder}/{package}")
        sys.path.insert(0, folder)
        try:
            importlib.invalidate_caches()
            return importlib.import_module(package).run
        finally:
            sys.path.remove(folder)


@pytest.mark.filterwarnings("ignore:coroutine")
@pytest.mark.parametrize("lowering, observe", [("steps", False), ("inline", False), ("steps", True)])
class TestAnAnswerToWaitForIsAFailure:
    """A plain ``test`` can give a coroutine, which counts as true. The compiled code fails with the words
    of the live run, and does not run the Filter."""

    @pytest.mark.parametrize("predicate, data", [(_GivesACoroutine, {}), (_GivesItInOneBranch, {"n": 1}),
                                                 (_GivesItInOneBranch, {"n": 2})])
    def test_the_two_runs_fail_with_the_same_words(self, lowering, observe, predicate, data):
        pipeline = _valve(predicate(), _Add())
        with pytest.raises(TypeError) as live:
            pipeline.run(Payload(dict(data)))
        run = _compiled(pipeline, lowering, observe=observe, package=f"answers_{next(_NUMBER)}")
        with pytest.raises(TypeError) as compiled:
            run(dict(data))
        assert str(compiled.value) == str(live.value)
        assert predicate.__name__ in str(live.value)

    def test_an_answer_that_is_false_still_skips_the_filter(self, lowering, observe):
        run = _compiled(_valve(_GivesItInOneBranch(), _Add()), lowering, observe=observe,
                        package=f"answers_{next(_NUMBER)}")
        assert "n" not in run({})


@pytest.mark.parametrize("lowering", LOWERINGS)
class TestTraceAndLineageAreRefused:
    def test_reading_trace_id(self, lowering):
        message = _refused(_one(_ReadsTrace()), lowering)
        assert "_ReadsTrace" in message and "trace_id" in message

    def test_reading_lineage(self, lowering):
        assert "lineage" in _refused(_one(_ReadsLineage()), lowering)

    def test_setting_trace(self, lowering):
        assert "with_trace" in _refused(_one(_SetsTrace()), lowering)


@pytest.mark.parametrize("lowering", LOWERINGS)
def test_a_plain_pipeline_still_exports(lowering):
    assert _export(_one(_Add()), lowering).get("files")



