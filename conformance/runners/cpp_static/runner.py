# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Conformance runner for compiled C++ (target ``cpp:static``).

    python runner.py < cases.json > results.json

For each case it writes the pipeline as C++ source, with a class for each step,
compiles it with ``codeupipe-compile``, and builds one program that runs all
the compiled modules. The compiled code is what is judged: a case that the
compiler refuses is reported as unsupported, with its reason.

The runner builds the compiler from the repository and downloads nothing.
"""

import json
import pathlib
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from codeupipe import Payload  # noqa: E402

from cpp_case.cpp_runner_pipeline import CppRunnerPipeline  # noqa: E402


def main():
    with tempfile.TemporaryDirectory(prefix="cup_cpp_static_") as workdir:
        out = CppRunnerPipeline().run(Payload({"cases": json.load(sys.stdin), "workdir": workdir}))
    json.dump(out.get("results"), sys.stdout)


if __name__ == "__main__":
    main()
