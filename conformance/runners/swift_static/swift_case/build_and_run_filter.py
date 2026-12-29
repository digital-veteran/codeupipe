# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""BuildAndRunFilter: build one program of the compiled modules, run it, and read what it printed."""

import json
import pathlib

from codeupipe import Payload

from .harness import PACKAGE, SINK, Harness
from .swift_tool import SwiftTool
from .unsupported import Unsupported


class BuildAndRunFilter:
    """Filter (sync).

    Input keys: ``cases``, ``modules``, ``workdir``.
    Output keys: ``modules`` (with ``fields``, the keys of each data), ``ran``: {case index: what the program
    printed for it}. A module that does not build is a fault of the compiler and stops the run.
    """

    def call(self, payload: Payload) -> Payload:
        root = pathlib.Path(payload.get("workdir")) / "program"
        source = root / "Sources"
        source.mkdir(parents=True)
        harness, codes, modules = Harness(), {}, []
        for index, (case, module) in enumerate(zip(payload.get("cases"), payload.get("modules"))):
            if "module" in module:
                try:
                    codes[index], fields = harness.case(index, case, module["module"])
                    self.write(source / f"Case{index}.swift", module["module"])
                    module = {**module, "fields": fields}
                except Unsupported as reason:
                    module = {"unsupported": str(reason)}
            modules.append(module)
        for name, text in {**harness.files(codes), "Sink.swift": SINK}.items():
            self.write(source / name, text)
        self.write(root / "Package.swift", PACKAGE)
        printed = SwiftTool().run(SwiftTool().build(root, "cases"))
        ran = {line["index"]: line for line in map(json.loads, printed.splitlines())}
        return payload.insert("modules", modules).insert("ran", ran)

    def write(self, path, text):
        path.write_text(text, encoding="utf-8")
