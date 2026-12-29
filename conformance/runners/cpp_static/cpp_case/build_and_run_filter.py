# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""BuildAndRunFilter: build one program of the compiled modules, run it, and read what it printed."""

import json
import pathlib

from codeupipe import Payload

from .cpp_tool import CppTool
from .harness import CMAKE, SINK, Harness
from .unsupported import Unsupported


class BuildAndRunFilter:
    """Filter (sync).

    Input keys: ``cases``, ``modules``, ``workdir``.
    Output keys: ``modules`` (with ``fields``, the keys of each struct), ``ran``: {case index: what the program
    printed for it}. A module that does not build is a fault of the compiler and stops the run.
    """

    def call(self, payload: Payload) -> Payload:
        root = pathlib.Path(payload.get("workdir")) / "program"
        root.mkdir(parents=True)
        harness, codes, modules = Harness(), {}, []
        for index, (case, module) in enumerate(zip(payload.get("cases"), payload.get("modules"))):
            if "module" in module:
                try:
                    codes[index], fields = harness.case(index, case, module["module"])
                    self.write(root / f"case{index}.hpp", module["module"])
                    module = {**module, "fields": fields}
                except Unsupported as reason:
                    module = {"unsupported": str(reason)}
            modules.append(module)
        for name, text in harness.files(codes).items():
            self.write(root / name, text)
        self.write(root / "sink.hpp", SINK)
        self.write(root / "CMakeLists.txt", CMAKE)
        printed = CppTool().run(str(CppTool().build(root, root / "build", "cases", "Debug")))
        ran = {line["index"]: line for line in map(json.loads, printed.splitlines())}
        return payload.insert("modules", modules).insert("ran", ran)

    def write(self, path, text):
        path.write_text(text, encoding="utf-8")
