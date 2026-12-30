# Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
"""PlanFilesFilter: where the component file and the test file go."""

import keyword
import pathlib

from codeupipe import Payload

from .refusal import Refusal


class PlanFilesFilter:
    """Filter (sync).

    Input keys: ``directory`` (relative to the root), ``snake``.
    Output keys: ``component_path`` and ``test_path`` (relative to the root,
    with ``/``), and ``module`` (the import path of the component). A
    directory that an import cannot name, such as ``my-dir`` or ``class``, is
    refused with exit code 2.
    """

    def call(self, payload: Payload) -> Payload:
        directory = pathlib.PurePosixPath(payload.get("directory") or ".")
        snake = payload.get("snake")
        component = (directory / (snake + ".py")).as_posix()
        parts = [part for part in directory.parts if part != "."] + [snake]
        for part in parts:
            if not part.isidentifier() or keyword.iskeyword(part):
                raise Refusal(2, "The directory %s cannot be used: %s cannot be a part of an import in Python."
                              % (payload.get("directory"), part))
        return (payload.insert("component_path", component)
                .insert("test_path", "tests/test_%s.py" % snake)
                .insert("module", ".".join(parts)))
