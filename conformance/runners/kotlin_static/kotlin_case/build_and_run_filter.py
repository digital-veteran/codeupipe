# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""BuildAndRunFilter: build one program of the compiled modules, run it, and read what it printed."""

import json
import pathlib

from codeupipe import Payload

from .gradle_tool import GradleTool
from .harness import BUILD, SINK, Harness
from .unsupported import Unsupported

_REPO = pathlib.Path(__file__).resolve().parents[4]


class BuildAndRunFilter:
    """Filter (sync).

    Input keys: ``cases``, ``modules``, ``workdir``.
    Output keys: ``modules`` (with ``fields``, the keys of each class), ``ran``: {case index: what the program
    printed for it}. A module that does not build is a fault of the compiler and stops the run.
    """

    def call(self, payload: Payload) -> Payload:
        root = pathlib.Path(payload.get("workdir")) / "program"
        source = root / "src/main/kotlin"
        source.mkdir(parents=True)
        harness, codes, modules = Harness(), {}, []
        for index, (case, module) in enumerate(zip(payload.get("cases"), payload.get("modules"))):
            if "module" in module:
                try:
                    codes[index], fields = harness.case(index, case, module["module"])
                    self.write(source / f"case{index}.kt", module["module"])
                    module = {**module, "fields": fields}
                except Unsupported as reason:
                    module = {"unsupported": str(reason)}
            modules.append(module)
        for name, text in {**harness.files(codes), "Sink.kt": SINK}.items():
            self.write(source / name, text)
        # The versions of the plugins are those of the repository.
        settings = (_REPO / "settings.gradle.kts").read_text(encoding="utf-8").split("rootProject.name")[0]
        self.write(root / "settings.gradle.kts", settings + 'rootProject.name = "cases"\n')
        self.write(root / "build.gradle.kts", BUILD)
        printed = GradleTool().run(GradleTool().build(root, "installDist", "build/install/cases"))
        ran = {int(line["index"]): line for line in map(json.loads, printed.splitlines())}
        return payload.insert("modules", modules).insert("ran", ran)

    def write(self, path, text):
        path.write_text(text, encoding="utf-8")
