# Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
"""Run the conformance cases against every target and judge them one way.

    python conformance/run.py                 # all targets
    python conformance/run.py python:run python:static-inline
    python conformance/run.py typescript:run
    python conformance/run.py rust:run
    python conformance/run.py go:run go:static

With no arguments, the TypeScript target runs only when the machine has
Node 22.18 or later, the Rust target only when it has cargo, and the Go
target only when it has go. A target that is named and cannot run is a
failure.

A runner executes cases and reports what happened. Only this file decides
pass or fail, so every target is held to exactly the same comparison.

Result per case and target:
    pass         every expectation matched
    partial      every expectation the target can observe matched, but some
                 (State, Hooks) it does not expose at all (fast static code)
    FAIL         something observable differed (details in the JSON report)
    unsupported  the target cannot express the case (e.g. compiled form of a
                 nested pipeline); reported, never counted as a pass
"""

import json
import os
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
REPO = HERE.parent
CASES = HERE / "cases"
RESULTS = HERE / "results"
sys.path.insert(0, str(HERE))

from codeupipe import Payload  # noqa: E402

from judging.cargo_probe import CargoProbe  # noqa: E402
from judging.default_targets_filter import DefaultTargetsFilter  # noqa: E402
from judging.go_probe import GoProbe  # noqa: E402
from judging.judge_pipeline import JudgePipeline  # noqa: E402
from judging.judge_results_filter import JudgeResultsFilter  # noqa: E402
from judging.load_cases_filter import LoadCasesFilter  # noqa: E402
from judging.node_probe import NodeProbe  # noqa: E402
from judging.process_launcher import ProcessLauncher  # noqa: E402

PYTHON = sys.executable


def _python(target):
    return {
        "cmd": [PYTHON, str(HERE / "runners/python/runner.py"), target],
        "env": {"PYTHONPATH": str(REPO)},
        "cwd": REPO,
    }


def _typescript(target):
    # Node runs the .ts file as it is. Nothing is built or downloaded.
    return {
        "cmd": ["node", str(HERE / "runners/typescript/runner.ts"), target],
        "env": {},
        "cwd": REPO,
    }


def _rust(target):
    # Built offline from the repository: the runner has no dependency to download.
    return {
        "cmd": ["cargo", "run", "--quiet", "--release", "--offline",
                "--manifest-path", str(HERE / "runners/rust/Cargo.toml"), "--", target],
        "env": {},
        "cwd": REPO,
    }


def _rust_static():
    # The compiled modules are built offline, with the compiler already built (see _NEEDS).
    return {"cmd": [sys.executable, str(HERE / "runners/rust_static/runner.py")], "env": _python("run")["env"],
            "cwd": REPO}


def _go(target):
    # Built from the repository: the runner's go.mod points at the runtime
    # with a replace, and GOPROXY=off makes sure that nothing is downloaded.
    return {
        "cmd": ["go", "run", ".", target],
        "env": {"GOFLAGS": "-mod=mod", "GOPROXY": "off", "GOWORK": "off"},
        "cwd": HERE / "runners/go",
    }


def _go_static():
    # The compiler is built from the repository by the runner itself.
    return {"cmd": [sys.executable, str(HERE / "runners/go_static/runner.py")], "env": _python("run")["env"],
            "cwd": REPO}


TARGETS = {
    "python:run": _python("run"),
    "python:run_async": _python("run_async"),
    "python:static-steps": _python("static-steps"),
    "python:static-inline": _python("static-inline"),
    "python:static-observe": _python("static-observe"),
    "typescript:run": _typescript("run"),
    "typescript:static": _typescript("static"),
    "rust:run": _rust("run"),
    "rust:run_async": _rust("run_async"),
    "rust:static": _rust_static(),
    "go:run": _go("run"),
    "go:static": _go_static(),
}


# cup: allow-plain reads the files of conformance/languages/ before the pipeline runs
def _languages():
    """The targets of the languages that have a file in languages/. See languages/README.md."""
    known = {"repo": str(REPO), "python": PYTHON, "exe": ".exe" if os.name == "nt" else "", "pathsep": os.pathsep}

    def fill(text):
        for key, value in known.items():
            text = text.replace("{%s}" % key, value)
        return text

    found = {}
    for path in sorted((HERE / "languages").glob("*.json")):
        for name, spec in json.loads(path.read_text(encoding="utf-8")).items():
            found[name] = {**spec, "cmd": [fill(part) for part in spec["cmd"]],
                           "env": {key: fill(value) for key, value in spec.get("env", {}).items()},
                           "cwd": fill(spec.get("cwd", "{repo}")),
                           "needs": [pathlib.Path(fill(need)) for need in spec.get("needs", [])]}
    return found


TARGETS.update(_languages())

# A static target runs a compile package, which must be there. TypeScript: its
# dependencies installed (npm ci at the repository root) and the built core
# package. Rust: the compiler built (cargo build --release in its directory).
_TYPESCRIPT_NEEDS = {  # cup: allow-plain a table of the paths that a target needs
    "rust:static": [REPO / "packages/codeupipe-compile-rs/target/release"
                    / ("codeupipe-compile.exe" if os.name == "nt" else "codeupipe-compile")],
    "typescript:static": [REPO / "node_modules/typescript",
                          REPO / "packages/codeupipe-ts/dist/index.js"],
    **{name: spec["needs"] for name, spec in TARGETS.items() if "needs" in spec},
}


# The judge is the pipeline in judging/. The functions below give its parts to the tests and to bench.py
# under the names that they had. Each one calls a step of the pipeline, so there is one judge.

def _node_runs_typescript():
    """Whether there is a Node that runs a .ts file as it is (22.18 or later)."""
    return NodeProbe().runs_typescript()


def _has_cargo():
    """Whether there is a cargo to build and run the Rust runner."""
    return CargoProbe().present()


def _has_go():
    """Whether there is a go to build and run the Go runner."""
    return GoProbe().present()


def default_targets():
    """Every target that this machine can run. TypeScript needs Node, the
    static TypeScript target needs its package to be installed, Rust needs
    cargo, and Go needs go."""
    return DefaultTargetsFilter(lambda: _node_runs_typescript(), lambda: _has_cargo(),
                                lambda: _has_go()).choose(TARGETS, _TYPESCRIPT_NEEDS)


def load_cases():
    return LoadCasesFilter().load(CASES)


def run_target(name, spec, cases):
    return ProcessLauncher().run(spec, cases)


def _norm(value):
    """JSON equality: 1 == 1.0, but true is not 1."""
    return JudgeResultsFilter().norm(value)


def judge(case, result):
    """Return (status, problems)."""
    return JudgeResultsFilter().judge(case, result)


def main(argv):
    pipeline = JudgePipeline(ProcessLauncher(), lambda: _node_runs_typescript(), lambda: _has_cargo(),
                             lambda: _has_go())
    out = pipeline.run(Payload({"cases_dir": CASES, "results_dir": RESULTS, "targets": TARGETS,
                                "needs": _TYPESCRIPT_NEEDS, "names": list(argv)}))
    print(out.get("markdown"))
    return out.get("exit_code")


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
