# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""LoadPipelinesFilter: import each pipeline that the arguments name."""

import importlib

from codeupipe import Payload
from codeupipe.compile.resolve_target import TargetError, resolve_target

from .place_of import place_of


class LoadPipelinesFilter:
    """Filter (sync).

    Input keys: ``targets`` (list of ``module:name``), ``errors`` (list).
    Output keys: ``pipelines``: a list of ``(target, pipeline, place)``, where
    ``place`` is the path and line of what the target names. ``errors`` with
    one line for each target that gives no Pipeline.
    """

    def call(self, payload: Payload) -> Payload:
        pipelines, errors = [], list(payload.get("errors", []))
        for target in payload.get("targets"):
            try:
                pipeline = resolve_target(target)
                pipeline._own_contract()  # refuse a wrong one, as a run does. Those of the steps were read when added
            except TargetError as error:
                errors.append(str(error))
            except Exception as error:  # noqa: BLE001 — the code of the pipeline itself failed
                errors.append("%s: %s: %s" % (target, type(error).__name__, error))
            else:
                module, _, name = target.partition(":")
                module = importlib.import_module(module)
                pipelines.append((target, pipeline, place_of(getattr(module, name), module)))
        return payload.insert("pipelines", pipelines).insert("errors", errors)
