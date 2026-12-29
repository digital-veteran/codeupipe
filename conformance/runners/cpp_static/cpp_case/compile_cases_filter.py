# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CompileCasesFilter: build codeupipe-compile, and compile each case with it."""

import pathlib
import subprocess

from codeupipe import Payload

from .cpp_tool import CppTool

_COMPILER_SOURCE = pathlib.Path(__file__).resolve().parents[4] / "packages/codeupipe-compile-cpp"
_BUILD = pathlib.Path(__file__).resolve().parents[1] / "build"


class CompileCasesFilter:
    """Filter (sync).

    Input keys: ``sources``.
    Output keys: ``modules``: for each case, the compiled module, or ``{"unsupported": reason}``. A refusal of the
    compiler (exit code 1) is unsupported; another failure stops the run.
    """

    def call(self, payload: Payload) -> Payload:
        compiler = CppTool().build(_COMPILER_SOURCE, _BUILD, "codeupipe-compile", "Release")
        return payload.insert("modules", [self.compile(compiler, index, source)
                                          for index, source in enumerate(payload.get("sources"))])

    def compile(self, compiler, index, source) -> dict:
        if "unsupported" in source:
            return source
        done = subprocess.run([str(compiler), source["path"], "CasePipeline", "--namespace", f"case{index}"],
                              capture_output=True, encoding="utf-8", timeout=120)
        if done.returncode == 1:
            refusal = done.stderr.strip().split(": ", 1)[-1]
            return {"unsupported": f"the compiler refuses: {refusal}"}
        if done.returncode != 0:
            raise RuntimeError(f"codeupipe-compile exited {done.returncode}: {done.stderr}")
        return {"module": done.stdout, "names": source["names"]}
