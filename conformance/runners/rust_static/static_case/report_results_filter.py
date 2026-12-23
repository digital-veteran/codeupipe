# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""ReportResultsFilter: what each case gave, in the form of the runner protocol."""

from codeupipe import Payload


class ReportResultsFilter:
    """Filter (sync).

    Input keys: ``cases``, ``modules``, ``ran``.
    Output keys: ``results``. Compiled code has no Pipeline object, so it reports no ``pipeline_state``.
    """

    def call(self, payload: Payload) -> Payload:
        results = [self.one(case, module, payload.get("ran").get(index))
                   for index, (case, module) in enumerate(zip(payload.get("cases"), payload.get("modules")))]
        return payload.insert("results", results)

    def one(self, case, module, ran) -> dict:
        if "unsupported" in module:
            return {"id": case["id"], "unsupported": module["unsupported"]}
        names = module["names"]

        def named(labels):
            return [names.get(label, label) for label in labels]

        result = {"id": case["id"], "taps": ran["taps"],
                  "input_after": case["input"] if ran["same"] else "changed",
                  "state": {key: named(ran[key]) for key in ("executed", "skipped", "errors")}}
        if "inner_states" in case.get("expect", {}):
            result["inner_states"] = [{key: named(labels) for key, labels in state.items()}
                                      for state in ran["inner"]]
        if ran["error"] is None:
            # A key that no step uses has no field: it stays with the caller, unchanged.
            kept = {key: value for key, value in case["input"].items() if key not in module["fields"]}
            result["output"] = {**kept, **ran["fields"]}
        else:
            result["error"] = ran["error"]
        if case.get("hooks"):
            events = (event.split(":", 1) for event in ran["hooks"])
            result["hooks"] = [f"{kind}:{names.get(label, label)}" for kind, label in events]
        return result
