# Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
"""RunTargetsFilter: run the cases on each target."""

from codeupipe import Payload

# A case can need something that not each target has. The judge does not send it to the others, and reports it as
# unsupported there. "sync_refusal": a sync ``run`` beside ``run_async``, which refuses an async step.
# "step_contracts": ``requires`` and ``ensures``, which every target has.
# "async_steps": an async step or Hook, which the targets with an async run or a compiled async form play. A sync
# ``run`` refuses it, so ``python:run`` and ``rust:run`` do not have it.
# "compiled_async": async steps in a compiled form, which only the Python static targets export so far.
_HAVE = {"sync_refusal": ("python:run", "rust:run"),
         "async_steps": ("python:run_async", "python:static-steps", "python:static-inline", "python:static-observe", "typescript:run", "typescript:static", "rust:run_async", "rust:static"),
         "compiled_async": ("python:static-steps", "python:static-inline", "python:static-observe"),
         "step_contracts": ("python:run", "python:run_async",
                            "python:static-steps", "python:static-inline", "python:static-observe",
                            "typescript:run", "typescript:static",
                            "rust:run", "rust:run_async", "rust:static",
                            "go:run", "go:static")}


class RunTargetsFilter:
    """Filter (sync).

    Input keys: ``names`` (the targets to run, in order), ``targets``
    ({name: how to start its runner}), ``cases``.
    Output keys: ``results`` ({name: {case id: result}}) for each target that
    ran, and ``target_errors`` ({name: reason}) for each one that did not.

    ``launcher`` runs one target: ``launcher.run(spec, cases)``.
    """

    def __init__(self, launcher):
        self.launcher = launcher

    def call(self, payload: Payload) -> Payload:
        targets, cases = payload.get("targets"), payload.get("cases")
        results, errors = {}, {}
        for name in payload.get("names"):
            playable = [case for case in cases if self.can_play(name, case)]
            found, error = self.launcher.run(targets[name], playable)
            if error:
                errors[name] = error
            else:
                left_out = {case["id"]: {"id": case["id"], "unsupported": f"the target has no {case['needs']}"}
                            for case in cases if not self.can_play(name, case)}
                results[name] = {**found, **left_out}
        return payload.insert("results", results).insert("target_errors", errors)

    def can_play(self, name, case) -> bool:
        return "needs" not in case or name in _HAVE[case["needs"]]
