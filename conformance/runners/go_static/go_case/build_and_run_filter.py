# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""BuildAndRunFilter: build one program of the compiled packages, run it, and read what it printed."""

import json
import pathlib

from codeupipe import Payload

from .go_tool import GoTool
from .harness import SINK, Harness
from .unsupported import Unsupported


class BuildAndRunFilter:
    """Filter (sync).

    Input keys: ``cases``, ``modules``, ``workdir``.
    Output keys: ``modules`` (with ``fields``, the keys of each struct), ``ran``: {case index: what the program
    printed for it}. A package that does not build is a fault of the compiler and stops the run.
    """

    def call(self, payload: Payload) -> Payload:
        root = pathlib.Path(payload.get("workdir")) / "program"
        harness, codes, modules = Harness(), {}, []
        for index, (case, module) in enumerate(zip(payload.get("cases"), payload.get("modules"))):
            if "module" in module:
                try:
                    codes[index], fields = harness.case(index, case, module["module"])
                    self.write(root / f"case{index}" / "case.go", module["module"])
                    module = {**module, "fields": fields}
                except Unsupported as reason:
                    module = {"unsupported": str(reason)}
            modules.append(module)
        self.write(root / "go.mod", "module cupstatic\n\ngo 1.22\n")
        self.write(root / "sink" / "sink.go", SINK)
        self.write(root / "main.go", harness.program(codes))
        printed = GoTool().run(root, "run", ".")
        ran = {line["index"]: line for line in map(json.loads, printed.splitlines())}
        return payload.insert("modules", modules).insert("ran", ran)

    def write(self, path, text):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
