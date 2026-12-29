# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""SwiftTool: builds a program with SwiftPM, and gives its path."""

import pathlib
import subprocess


# cup: allow-plain the edge to Swift, for the steps of this runner
class SwiftTool:
    def build(self, root, product) -> pathlib.Path:
        command = ["swift", "build", "--product", product]
        self.run(*command, cwd=root)
        return pathlib.Path(self.run(*command, "--show-bin-path", cwd=root).strip()) / product

    def run(self, *command, cwd=None) -> str:
        done = subprocess.run([str(part) for part in command], cwd=cwd, capture_output=True, encoding="utf-8",
                              timeout=900, stdin=subprocess.DEVNULL)
        if done.returncode != 0:
            raise RuntimeError(f"{command[0]} failed:\n{done.stdout[-4000:]}\n{done.stderr[-3000:]}")
        return done.stdout
