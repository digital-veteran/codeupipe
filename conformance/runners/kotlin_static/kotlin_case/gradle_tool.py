# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""GradleTool: builds a program with Gradle, and gives the path of its start script."""

import os
import pathlib
import shutil
import subprocess
import tempfile


# cup: allow-plain the edge to Gradle, for the steps of this runner
class GradleTool:
    def build(self, root, task, install, *options) -> pathlib.Path:
        """``install`` is the folder that installDist makes, under ``root``. It has the name of the program."""
        gradle = shutil.which("gradle") or "gradle"
        self.run(gradle, "--quiet", "--console=plain", *options, task, cwd=root)
        folder = pathlib.Path(root) / install
        return folder / "bin" / (folder.name + (".bat" if os.name == "nt" else ""))

    def run(self, *command, cwd=None) -> str:
        # The output goes to a file. Gradle leaves a process behind that, on Windows, keeps the pipe
        # of its parent open, and the read of a pipe ends only when every process closes it.
        options = {"mode": "w+", "encoding": "utf-8", "errors": "replace"}
        with tempfile.TemporaryFile(**options) as out, tempfile.TemporaryFile(**options) as err:
            done = subprocess.run([str(part) for part in command], cwd=cwd, stdout=out, stderr=err,
                                  timeout=600, stdin=subprocess.DEVNULL)
            out.seek(0)
            err.seek(0)
            if done.returncode != 0:
                raise RuntimeError(f"{command[0]} failed:\n{out.read()[-2000:]}\n{err.read()[-3000:]}")
            return out.read()
