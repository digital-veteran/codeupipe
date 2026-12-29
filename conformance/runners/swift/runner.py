# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Build the Swift runner from the repository, and run it (targets ``swift:run``, ``swift:run_async`` and ``bench:run``).

    python runner.py run < cases.json > results.json

The build downloads nothing.
"""

import pathlib
import subprocess
import sys

REPO = pathlib.Path(__file__).resolve().parents[3]
BUILD = ["swift", "build", "--configuration", "release", "--product", "cup-runner"]


# cup: allow-plain the entry of the script: it builds the runner and starts it
def main(target):
    done = subprocess.run(BUILD, cwd=REPO, capture_output=True, encoding="utf-8", stdin=subprocess.DEVNULL)
    if done.returncode != 0:
        sys.exit("the Swift runner does not build:\n" + done.stdout[-4000:] + done.stderr[-4000:])
    folder = subprocess.run([*BUILD, "--show-bin-path"], cwd=REPO, capture_output=True, encoding="utf-8", check=True)
    return subprocess.run([str(pathlib.Path(folder.stdout.strip()) / "cup-runner"), target]).returncode


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
