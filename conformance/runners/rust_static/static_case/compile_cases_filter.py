# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CompileCasesFilter: compile each case with codeupipe-compile."""

import os
import pathlib
import subprocess

from codeupipe import Payload

_REPO = pathlib.Path(__file__).resolve().parents[4]
COMPILER = (_REPO / "packages/codeupipe-compile-rs/target/release"  # cup: allow-plain where the built compiler is
            / ("codeupipe-compile.exe" if os.name == "nt" else "codeupipe-compile"))


class CompileCasesFilter:
    """Filter (sync).

    Input keys: ``sources``.
    Output keys: ``modules``: for each case, the compiled module, or ``{"unsupported": reason}``. A refusal of the
    compiler (exit code 1) is unsupported; another failure stops the run.
    """

    def call(self, payload: Payload) -> Payload:
        return payload.insert("modules", [self.compile(source) for source in payload.get("sources")])

    def compile(self, source) -> dict:
        if "unsupported" in source:
            return source
        done = subprocess.run([str(COMPILER), source["path"], "CasePipeline"],
                              capture_output=True, encoding="utf-8", timeout=120)
        if done.returncode == 1:
            refusal = done.stderr.strip().split("  ", 1)[-1]
            return {"unsupported": f"the compiler refuses: {refusal}"}
        if done.returncode != 0:
            raise RuntimeError(f"codeupipe-compile exited {done.returncode}: {done.stderr}")
        return {"module": done.stdout, "names": source["names"]}
