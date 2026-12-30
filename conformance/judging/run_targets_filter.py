# Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
"""RunTargetsFilter: run the cases on each target."""

from codeupipe import Payload

# A case can need something that not each target has. The judge does not send it to the others, and reports it as
# unsupported there. "sync_refusal": a sync ``run`` beside ``run_async``, which refuses an async step.
# "async_steps": a run that waits for an async step and an async Hook. A sync ``run`` refuses them, and Go has none.
_HAVE = {"sync_refusal": ("python:run", "rust:run"),
         "async_steps": ("python:run_async", "python:static-steps", "python:static-inline", "python:static-observe",
                         "typescript:run", "typescript:static", "rust:run_async", "rust:static")}
# A target of conformance/languages/ says what it has itself, in ``plays``.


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
            playable = [case for case in cases if self.can_play(name, case, targets)]
            found, error = self.launcher.run(targets[name], playable)
            if error:
                errors[name] = error
            else:
                left_out = {case["id"]: {"id": case["id"], "unsupported": f"the target has no {case['needs']}"}
                            for case in cases if not self.can_play(name, case, targets)}
                results[name] = {**found, **left_out}
        return payload.insert("results", results).insert("target_errors", errors)

    def can_play(self, name, case, targets) -> bool:
        if "needs" not in case or case["needs"] in targets[name].get("plays", ()):
            return True
        return name in _HAVE[case["needs"]]
