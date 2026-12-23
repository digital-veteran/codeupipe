# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Conformance runner for compiled Rust (target ``rust:static``).

    python runner.py < cases.json > results.json

For each case it writes the pipeline as Rust source, with a type for each
step, compiles it with ``codeupipe-compile``, and builds one program that
runs all the compiled modules. The compiled code is what is judged: a case
that the compiler refuses is reported as unsupported, with its reason.

The compiler must be built first (``cargo build --release`` in
``packages/codeupipe-compile-rs``). The runner downloads nothing.
"""

import json
import pathlib
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from codeupipe import Payload  # noqa: E402

from static_case.static_runner_pipeline import StaticRunnerPipeline  # noqa: E402



def main():
    with tempfile.TemporaryDirectory(prefix="cup_static_") as workdir:
        out = StaticRunnerPipeline().run(Payload({"cases": json.load(sys.stdin), "workdir": workdir}))
    json.dump(out.get("results"), sys.stdout)


if __name__ == "__main__":
    main()
