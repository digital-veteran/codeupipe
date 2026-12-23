# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CompileCasesFilter: build codeupipe-compile, and compile each case with it."""

import os
import pathlib
import subprocess

from codeupipe import Payload

from .go_tool import GoTool

_COMPILER_SOURCE = pathlib.Path(__file__).resolve().parents[4] / "packages/codeupipe-compile-go"


class CompileCasesFilter:
    """Filter (sync).

    Input keys: ``sources``, ``workdir``.
    Output keys: ``modules``: for each case, the compiled package, or ``{"unsupported": reason}``. A refusal of the
    compiler (exit code 1) is unsupported; another failure stops the run.
    """

    def call(self, payload: Payload) -> Payload:
        name = "codeupipe-compile.exe" if os.name == "nt" else "codeupipe-compile"
        compiler = pathlib.Path(payload.get("workdir")) / name
        GoTool().run(_COMPILER_SOURCE, "build", "-o", str(compiler), "./codeupipe-compile")
        return payload.insert("modules", [self.compile(compiler, index, source)
                                          for index, source in enumerate(payload.get("sources"))])

    def compile(self, compiler, index, source) -> dict:
        if "unsupported" in source:
            return source
        done = subprocess.run([str(compiler), source["path"], "CasePipeline", "--package", f"case{index}"],
                              capture_output=True, encoding="utf-8", timeout=120)
        if done.returncode == 1:
            refusal = done.stderr.strip().split("  ", 1)[-1]
            return {"unsupported": f"the compiler refuses: {refusal}"}
        if done.returncode != 0:
            raise RuntimeError(f"codeupipe-compile exited {done.returncode}: {done.stderr}")
        return {"module": done.stdout, "names": source["names"]}
