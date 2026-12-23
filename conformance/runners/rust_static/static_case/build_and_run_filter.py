# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""BuildAndRunFilter: build one program of the compiled modules, run it, and read what it printed."""

import json
import pathlib
import subprocess

from codeupipe import Payload

from .harness import Harness
from .unsupported import Unsupported

_MANIFEST = """[package]
name = "cup-static-cases"
version = "0.0.0"
edition = "2021"

[workspace]
"""


class BuildAndRunFilter:
    """Filter (sync).

    Input keys: ``cases``, ``modules``, ``workdir``.
    Output keys: ``modules`` (with ``fields``, the keys of each struct), ``ran``: {case index: what the program
    printed for it}. A module that does not build is a fault of the compiler and stops the run.
    """

    def call(self, payload: Payload) -> Payload:
        root = pathlib.Path(payload.get("workdir")) / "crate"
        (root / "src").mkdir(parents=True)
        harness, codes, modules = Harness(), {}, []
        for index, (case, module) in enumerate(zip(payload.get("cases"), payload.get("modules"))):
            if "module" in module:
                try:
                    codes[index], fields = harness.case(index, case, module["module"])
                    (root / "src" / f"case_{index}_compiled.rs").write_text(module["module"], encoding="utf-8")
                    module = {**module, "fields": fields}
                except Unsupported as reason:
                    module = {"unsupported": str(reason)}
            modules.append(module)
        (root / "Cargo.toml").write_text(_MANIFEST, encoding="utf-8")
        (root / "src" / "main.rs").write_text(harness.program(codes), encoding="utf-8")
        done = subprocess.run(["cargo", "run", "--quiet", "--offline", "--manifest-path", str(root / "Cargo.toml"),
                               "--target-dir", str(root / "target")],
                              capture_output=True, encoding="utf-8", timeout=600)
        if done.returncode != 0:
            raise RuntimeError(f"the compiled modules do not build or run:\n{done.stderr[-4000:]}")
        ran = {line["index"]: line for line in map(json.loads, done.stdout.splitlines())}
        return payload.insert("modules", modules).insert("ran", ran)
