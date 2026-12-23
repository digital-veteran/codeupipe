# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""WriteSourcesFilter: the Rust source of each case that can be written."""

import pathlib

from codeupipe import Payload

from .case_source import CaseSource
from .unsupported import Unsupported


class WriteSourcesFilter:
    """Filter (sync).

    Input keys: ``cases``, ``workdir``.
    Output keys: ``sources``: for each case, ``{"path", "names"}`` or ``{"unsupported": reason}``.
    """

    def call(self, payload: Payload) -> Payload:
        workdir = pathlib.Path(payload.get("workdir"))
        sources = []
        for index, case in enumerate(payload.get("cases")):
            writer = CaseSource(case)
            try:
                text = writer.write()
            except Unsupported as reason:
                sources.append({"unsupported": str(reason)})
                continue
            path = workdir / f"case_{index}.rs"
            path.write_text(text, encoding="utf-8")
            sources.append({"path": str(path), "names": writer.names})
        return payload.insert("sources", sources)
