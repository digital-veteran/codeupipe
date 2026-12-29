# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Build the C++ runner from the repository, and run it (targets ``cpp:run`` and ``bench:run``).

    python runner.py run < cases.json > results.json

The runner has no dependency, so nothing is downloaded.
"""

import os
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent


# cup: allow-plain the entry of the script: it builds the runner and starts it
def main(target):
    build = HERE / "build"
    for command in (["cmake", "-S", str(HERE), "-B", str(build), "-DCMAKE_BUILD_TYPE=Release"],
                    ["cmake", "--build", str(build), "--config", "Release", "--parallel"]):
        done = subprocess.run(command, capture_output=True, encoding="utf-8")
        if done.returncode != 0:
            sys.exit("the C++ runner does not build:\n" + done.stdout[-4000:] + done.stderr[-4000:])
    program = build / ("cup-runner.exe" if os.name == "nt" else "cup-runner")
    return subprocess.run([str(program), target]).returncode


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
