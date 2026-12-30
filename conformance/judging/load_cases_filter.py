"""LoadCasesFilter: read the conformance cases from disk."""

import json
import pathlib

from codeupipe import Payload


class LoadCasesFilter:
    """Filter (sync).

    Input keys: ``cases_dir`` (the directory of the ``*.json`` case files).
    Output keys: ``cases`` (each case, in the order of the file names). Two
    cases with the same id stop the run.

    ``cases_dir/languages/<lang>.json`` gives what the cases of ``codeupipe
    add`` expect in one more language: ``{"files": {case id: [path]}, "given":
    {case id: {path: text}}}``. A case that makes files and that the language
    does not have stops the run.
    """

    def call(self, payload: Payload) -> Payload:
        return payload.insert("cases", self.load(payload.get("cases_dir")))

    def load(self, cases_dir) -> list:
        cases = []
        for path in sorted(pathlib.Path(cases_dir).glob("*.json")):
            cases.extend(json.loads(path.read_text()))
        ids = [case["id"] for case in cases]
        duplicates = {i for i in ids if ids.count(i) > 1}
        if duplicates:
            raise SystemExit(f"duplicate case ids: {sorted(duplicates)}")
        for path in sorted(pathlib.Path(cases_dir).glob("languages/*.json")):
            self.add_language(cases, path.stem, json.loads(path.read_text()))
        return cases

    def add_language(self, cases, lang, table):
        missing = [case["id"] for case in cases
                   if case["id"] not in table["files"] and any(case["expect"]["files"].values())]
        if missing:
            raise SystemExit(f"{lang} has no files for the cases: {missing}")
        for case in cases:
            case["expect"]["files"][lang] = table["files"].get(case["id"], [])
            if case["id"] in table.get("given", {}):
                case.setdefault("given", {})[lang] = table["given"][case["id"]]
