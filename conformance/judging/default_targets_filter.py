# Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
"""DefaultTargetsFilter: each target that this machine can run."""

import shutil

from codeupipe import Payload


class DefaultTargetsFilter:
    """Filter (sync).

    Input keys: ``targets`` ({name: how to start its runner}), ``needs``
    ({name: paths that must exist for the target}).
    Output keys: ``names``. A Python target always runs. A TypeScript target
    needs a Node that runs ``.ts`` files, and the paths of ``needs``. A Rust
    target needs ``cargo`` and the paths of ``needs``, and a Go target needs ``go``.
    A target that names its ``tools`` (conformance/languages/) needs each of
    them, and the paths of ``needs``.

    ``node_runs_typescript``, ``has_cargo`` and ``has_go`` are functions with
    no arguments that say if the machine has such a Node, a ``cargo`` and a
    ``go``. ``has_tool`` says if the machine has the command with that name.
    """

    def __init__(self, node_runs_typescript, has_cargo=lambda: False, has_go=lambda: False,
                 has_tool=lambda name: shutil.which(name) is not None):
        self.node_runs_typescript = node_runs_typescript
        self.has_cargo = has_cargo
        self.has_go = has_go
        self.has_tool = has_tool

    def call(self, payload: Payload) -> Payload:
        return payload.insert("names", self.choose(payload.get("targets"), payload.get("needs", {})))

    def choose(self, targets, needs) -> list:
        return [name for name in targets if self.can_run(name, needs, targets[name].get("tools"))]

    def can_run(self, name, needs, tools=None) -> bool:
        if tools:
            return all(map(self.has_tool, tools)) and all(path.exists() for path in needs.get(name, []))
        if name.startswith("rust:"):
            return self.has_cargo() and all(path.exists() for path in needs.get(name, []))
        if name.startswith("go:"):
            return self.has_go()
        if not name.startswith("typescript:"):
            return True
        return self.node_runs_typescript() and all(path.exists() for path in needs.get(name, []))
