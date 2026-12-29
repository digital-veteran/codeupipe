# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Build the Kotlin runner from the repository, and run it (targets ``kotlin:run``, ``kotlin:run_async`` and ``bench:run``).

    python runner.py run < cases.json > results.json

The first build downloads the Kotlin plugin of Gradle. The runner itself has no dependency.
"""

import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parents[2]


# cup: allow-plain the entry of the script: it builds the runner and starts it
def main(target):
    gradle = shutil.which("gradle") or sys.exit("gradle is not on the PATH")
    # The output goes to a file. Gradle leaves a process behind that, on Windows, keeps the pipe
    # of its parent open, and the read of a pipe ends only when every process closes it.
    with tempfile.TemporaryFile("w+", encoding="utf-8", errors="replace") as printed:
        done = subprocess.run([gradle, "--quiet", "--console=plain", ":runner:installDist"], cwd=REPO,
                              stdout=printed, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
        printed.seek(0)
        if done.returncode != 0:
            sys.exit("the Kotlin runner does not build:\n" + printed.read()[-8000:])
    program = HERE / "build/install/cup-runner/bin" / ("cup-runner.bat" if os.name == "nt" else "cup-runner")
    return subprocess.run([str(program), target]).returncode


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
