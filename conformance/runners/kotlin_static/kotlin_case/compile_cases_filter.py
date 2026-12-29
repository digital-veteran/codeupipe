# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CompileCasesFilter: build codeupipe-compile, and compile each case with it."""

import concurrent.futures
import pathlib
import subprocess

from codeupipe import Payload

from .gradle_tool import GradleTool

_REPO = pathlib.Path(__file__).resolve().parents[4]
_INSTALL = "packages/codeupipe-compile-kt/build/install/codeupipe-compile"


class CompileCasesFilter:
    """Filter (sync).

    Input keys: ``sources``.
    Output keys: ``modules``: for each case, the compiled module, or ``{"unsupported": reason}``. A refusal of the
    compiler (exit code 1) is unsupported; another failure stops the run.
    """

    def call(self, payload: Payload) -> Payload:
        compiler = GradleTool().build(_REPO, ":codeupipe-compile-kt:installDist", _INSTALL)
        # Each run of the compiler starts a JVM.
        with concurrent.futures.ThreadPoolExecutor(4) as pool:
            modules = pool.map(lambda item: self.compile(compiler, *item), enumerate(payload.get("sources")))
            return payload.insert("modules", list(modules))

    def compile(self, compiler, index, source) -> dict:
        if "unsupported" in source:
            return source
        out = pathlib.Path(source["path"]).parent / f"case{index}.module"
        done = subprocess.run([str(compiler), source["path"], "CasePipeline", "--package", f"case{index}", "--out", str(out)],
                              capture_output=True, encoding="utf-8", timeout=120)
        if done.returncode == 1:
            refusal = done.stderr.strip().splitlines()[-1].split(": ", 1)[-1]
            return {"unsupported": f"the compiler refuses: {refusal}"}
        if done.returncode != 0:
            raise RuntimeError(f"codeupipe-compile exited {done.returncode}: {done.stderr}")
        return {"module": out.read_text(encoding="utf-8"), "names": source["names"]}
