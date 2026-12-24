"""Compiled async steps: an async call, observe or test, and async Hooks.

A pipeline with an async step exports as ``async def run``. Each async
step is awaited; a sync step stays sync inside that run. The compiled form
must give what the dynamic ``run_async`` gives: the same output, the same
Tap log, and in observable mode the same State and the same Hook events.

Sync pipelines are not touched by any of this: their output has no
``async`` in it (``test_sync_pipeline_keeps_the_sync_output``).
"""

import asyncio
import importlib
import sys

import pytest

from codeupipe import Payload, Pipeline, State
from codeupipe.compile import build_export_pipeline_v2

LOWERINGS = ["steps", "inline"]

from tests.compile.fixtures.async_sink import LOG  # what the taps observed, in order


class _Add:
    def call(self, payload):
        return payload.insert("n", payload.get("n", 0) + 1)


class _AsyncDouble:
    async def call(self, payload):
        await asyncio.sleep(0)
        return payload.insert("n", payload.get("n", 0) * 2)


class _AsyncNoAwait:
    async def call(self, payload):
        return payload.insert("tag", "no-await")


class _AsyncFail:
    async def call(self, payload):
        await asyncio.sleep(0)
        raise RuntimeError("async step failed")


class _AsyncAudit:
    async def observe(self, payload):
        await asyncio.sleep(0)
        LOG.append(payload.get("n"))


class _SyncTap:
    def observe(self, payload):
        LOG.append(payload.get("n"))


class _AsyncTapFail:
    async def observe(self, payload):
        await asyncio.sleep(0)
        raise ValueError("sink down")


class _AtLeast:
    """A sync predicate, for comparison."""

    def __init__(self, limit):
        self.limit = limit

    def test(self, payload):
        return payload.get("n", 0) >= self.limit


class _AsyncAtLeast:
    """An async predicate: its test awaits before it answers."""

    def __init__(self, limit):
        self.limit = limit

    async def test(self, payload):
        await asyncio.sleep(0)
        return payload.get("n", 0) >= self.limit


class _Recorder:
    """An async Hook: its methods are coroutines, so the run awaits them."""

    def __init__(self):
        self.events = []

    async def before(self, step, payload):
        await asyncio.sleep(0)
        self.events.append(f"before:{step or ''}")

    async def after(self, step, payload):
        await asyncio.sleep(0)
        self.events.append(f"after:{step or ''}")

    async def on_error(self, step, error, payload):
        await asyncio.sleep(0)
        self.events.append(f"error:{step or ''}")


class _SyncRecorder:
    """A sync Hook, to pass to an async run: ``_settle`` lets it return None."""

    def __init__(self):
        self.events = []

    def before(self, step, payload):
        self.events.append(f"before:{step or ''}")

    def after(self, step, payload):
        self.events.append(f"after:{step or ''}")

    def on_error(self, step, error, payload):
        self.events.append(f"error:{step or ''}")


class SubPipeline(Pipeline):
    """A named pipeline type, so that it can be nested (its label is its name)."""


def _export(pipeline, lowering="steps", observe=False):
    out = build_export_pipeline_v2(write=False).run(
        Payload({"pipeline": pipeline, "pattern": "flat", "lowering": lowering, "observe": observe}))
    return out.get("files") or []


def _load(files, root):
    """Write the exported files and import them, as a customer would."""
    for name in [m for m in sys.modules if m == "steps" or m.startswith("steps.")]:
        del sys.modules[name]
    for f in files:
        target = root / f["path"]
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(f["content"])
    package_parent = str(root / "src")
    sys.path.insert(0, package_parent)
    try:
        return importlib.import_module("steps")
    finally:
        sys.path.remove(package_parent)


def _pipeline_module(files):
    return next(f["content"] for f in files if f["path"].endswith("pipeline.py"))


def _dynamic(pipeline, data, state=None):
    return asyncio.run(pipeline.run_async(Payload(dict(data)), state)).to_dict()


@pytest.fixture(autouse=True)
def _clear_log():
    LOG.clear()
    yield
    LOG.clear()


@pytest.mark.parametrize("lowering", LOWERINGS)
class TestAsyncFilterAndTap:
    def test_run_becomes_a_coroutine_function(self, lowering, tmp_path):
        p = Pipeline()
        p.add_filter(_AsyncDouble())
        assert "async def run(data):" in _pipeline_module(_export(p, lowering))

    def test_output_and_tap_log_match_run_async(self, lowering, tmp_path):
        def make():
            p = Pipeline()
            p.add_filter(_Add())
            p.add_filter(_AsyncDouble())
            p.add_tap(_AsyncAudit())
            p.add_filter(_AsyncDouble())
            return p

        want = _dynamic(make(), {"n": 1})
        want_log = list(LOG)
        LOG.clear()

        package = _load(_export(make(), lowering), tmp_path)
        got = asyncio.run(package.run({"n": 1}))

        assert got == want == {"n": 8}
        assert LOG == want_log == [4]

    def test_async_step_without_await_is_awaited_too(self, lowering, tmp_path):
        p = Pipeline()
        p.add_filter(_AsyncNoAwait())
        package = _load(_export(p, lowering), tmp_path)
        assert asyncio.run(package.run({})) == {"tag": "no-await"}

    def test_failing_async_tap_never_halts_the_run(self, lowering, tmp_path):
        p = Pipeline()
        p.add_filter(_Add())
        p.add_tap(_AsyncTapFail())
        p.add_filter(_Add())
        package = _load(_export(p, lowering), tmp_path)
        assert asyncio.run(package.run({})) == {"n": 2}

    def test_failing_async_step_raises_its_error(self, lowering, tmp_path):
        p = Pipeline()
        p.add_filter(_Add())
        p.add_filter(_AsyncFail())
        package = _load(_export(p, lowering), tmp_path)
        with pytest.raises(RuntimeError, match="async step failed"):
            asyncio.run(package.run({}))

    def test_sync_pipeline_keeps_the_sync_output(self, lowering, tmp_path):
        p = Pipeline()
        p.add_filter(_Add())
        p.add_tap(_SyncTap())
        files = _export(p, lowering)
        for f in files:
            assert "async def" not in f["content"], f["path"]
            assert "await " not in f["content"], f["path"]
        assert "def run(data):" in _pipeline_module(files)


@pytest.mark.parametrize("lowering", LOWERINGS)
class TestAsyncValve:
    """The predicate of a Valve is awaited when its ``test`` is a coroutine.

    The expected values are written out: the dynamic ``run_async`` does not
    await an async predicate, so its result is a truthy coroutine, not the
    answer. docs/compile.md, "Async steps", records this difference.
    """

    @pytest.mark.parametrize("n, want", [(1, {"n": 1}), (10, {"n": 11})])
    def test_async_predicate_gates_a_sync_filter(self, lowering, n, want, tmp_path):
        p = Pipeline()
        p.add_valve(_AsyncAtLeast(5), _Add())
        package = _load(_export(p, lowering), tmp_path)
        assert asyncio.run(package.run({"n": n})) == want

    @pytest.mark.parametrize("n, want", [(1, {"n": 1}), (10, {"n": 20})])
    def test_async_predicate_gates_an_async_filter(self, lowering, n, want, tmp_path):
        p = Pipeline()
        p.add_valve(_AsyncAtLeast(5), _AsyncDouble())
        package = _load(_export(p, lowering), tmp_path)
        assert asyncio.run(package.run({"n": n})) == want

    @pytest.mark.parametrize("n", [1, 10])
    def test_sync_predicate_gates_an_async_filter(self, lowering, n, tmp_path):
        def make():
            p = Pipeline()
            p.add_valve(_AtLeast(5), _AsyncDouble())
            return p

        want = _dynamic(make(), {"n": n})
        package = _load(_export(make(), lowering), tmp_path)
        assert asyncio.run(package.run({"n": n})) == want

    def test_the_predicate_is_awaited_in_the_emitted_code(self, lowering):
        p = Pipeline()
        p.add_valve(_AsyncAtLeast(5), _Add())
        code = "".join(f["content"] for f in _export(p, lowering))
        assert "await " in code


class TestAsyncObservable:
    """Observable export (steps layout): State and Hooks, as the dynamic run_async reports them."""

    def _pipeline(self, hook):
        p = Pipeline()
        p.add_filter(_Add())
        p.add_valve(_AtLeast(5), _AsyncDouble())
        p.add_tap(_AsyncAudit())
        p.use_hook(hook)
        return p

    @pytest.mark.parametrize("n", [1, 10])
    def test_async_hooks_see_what_the_dynamic_run_sees(self, n, tmp_path):
        dyn_hook = _Recorder()
        dynamic = self._pipeline(dyn_hook)
        state = State()
        want = asyncio.run(dynamic.run_async(Payload({"n": n}), state)).to_dict()
        want_log = list(LOG)
        LOG.clear()

        package = _load(_export(self._pipeline(_Recorder()), observe=True), tmp_path)
        got_hook = _Recorder()
        got_state = {}
        got = asyncio.run(package.run({"n": n}, state=got_state, hooks=[got_hook]))

        assert got == want
        assert LOG == want_log
        assert got_hook.events == dyn_hook.events
        assert got_state["executed"] == list(state.executed)
        assert got_state["skipped"] == list(state.skipped)
        assert got_state["errors"] == [step for step, _e in state.errors]

    def test_the_run_is_async_because_of_the_hooks_alone(self, tmp_path):
        p = Pipeline()
        p.add_filter(_Add())
        p.use_hook(_Recorder())
        files = _export(p, observe=True)
        assert "async def run(data, state=None" in _pipeline_module(files)

    def test_a_sync_hook_passed_to_an_async_run_is_fine(self, tmp_path):
        dyn_hook = _Recorder()
        dynamic = self._pipeline(dyn_hook)
        asyncio.run(dynamic.run_async(Payload({"n": 1}), State()))
        LOG.clear()

        package = _load(_export(self._pipeline(_Recorder()), observe=True), tmp_path)
        sync_hook = _SyncRecorder()
        asyncio.run(package.run({"n": 1}, state={}, hooks=[sync_hook]))
        assert sync_hook.events == dyn_hook.events

    def test_failure_reaches_on_error_hooks_in_order(self, tmp_path):
        def make():
            p = Pipeline()
            p.add_filter(_Add())
            p.add_filter(_AsyncFail())
            return p

        dyn_hook = _Recorder()
        dynamic = make()
        dynamic.use_hook(dyn_hook)
        with pytest.raises(RuntimeError):
            asyncio.run(dynamic.run_async(Payload({})))

        got_hook = _Recorder()
        pipeline = make()
        pipeline.use_hook(_Recorder())
        package = _load(_export(pipeline, observe=True), tmp_path)
        with pytest.raises(RuntimeError):
            asyncio.run(package.run({}, state={}, hooks=[got_hook]))
        assert got_hook.events == dyn_hook.events
        assert got_hook.events[-2:] == ["error:_AsyncFail", "error:"]

    def test_nested_pipeline_with_async_steps_is_one_step(self, tmp_path):
        def make():
            inner = SubPipeline()
            inner.add_filter(_AsyncDouble())
            inner.add_tap(_AsyncAudit())
            outer = Pipeline()
            outer.add_filter(_Add())
            outer.add_pipeline(inner)
            outer.use_hook(_Recorder())
            return outer

        dyn_hook = _Recorder()
        dynamic = make()
        dynamic.use_hook(dyn_hook)
        state = State()
        want = asyncio.run(dynamic.run_async(Payload({"n": 1}), state)).to_dict()
        want_log = list(LOG)
        LOG.clear()

        got_hook = _Recorder()
        package = _load(_export(make(), observe=True), tmp_path)
        got_state = {}
        got = asyncio.run(package.run({"n": 1}, state=got_state, hooks=[got_hook]))
        assert got == want
        assert LOG == want_log
        assert got_hook.events == dyn_hook.events
        assert got_state["executed"] == list(state.executed)

    def test_a_sync_pipeline_with_observe_keeps_the_sync_output(self, tmp_path):
        p = Pipeline()
        p.add_filter(_Add())
        files = _export(p, observe=True)
        for f in files:
            assert "async def" not in f["content"], f["path"]
            assert "await " not in f["content"], f["path"]
        assert "def run(data, state=None, hooks=None, timing=False, trace_id=None):" in _pipeline_module(files)
