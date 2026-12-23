# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""GoTool: runs the go command with nothing to download."""

import os
import subprocess


# cup: allow-plain the edge to the go command, for the steps of this runner
class GoTool:
    def run(self, folder, *args) -> str:
        env = {**os.environ, "GOFLAGS": "-mod=mod", "GOPROXY": "off", "GOWORK": "off"}
        done = subprocess.run(["go", *args], cwd=folder, env=env, capture_output=True, encoding="utf-8", timeout=600)
        if done.returncode != 0:
            raise RuntimeError(f"go {args[0]} failed:\n{done.stderr[-4000:]}")
        return done.stdout
