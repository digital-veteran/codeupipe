# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""GradleTool: builds a program with Gradle, and gives the path of its start script."""

import os
import pathlib
import shutil
import subprocess


# cup: allow-plain the edge to Gradle, for the steps of this runner
class GradleTool:
    def build(self, root, task, install, *options) -> pathlib.Path:
        """``install`` is the folder that installDist makes, under ``root``. It has the name of the program."""
        gradle = shutil.which("gradle") or "gradle"
        self.run(gradle, "--quiet", "--console=plain", *options, task, cwd=root)
        folder = pathlib.Path(root) / install
        return folder / "bin" / (folder.name + (".bat" if os.name == "nt" else ""))

    def run(self, *command, cwd=None) -> str:
        done = subprocess.run([str(part) for part in command], cwd=cwd, capture_output=True, encoding="utf-8",
                              timeout=600, stdin=subprocess.DEVNULL)
        if done.returncode != 0:
            raise RuntimeError(f"{command[0]} failed:\n{done.stdout[-2000:]}\n{done.stderr[-3000:]}")
        return done.stdout
