# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""RustLiteral: a JSON value as Rust source. The compiled struct has number, bool and text keys only."""

from .unsupported import Unsupported


# cup: allow-plain a value written as Rust source, for the steps of this runner
class RustLiteral:
    def kind(self, value) -> str:
        if isinstance(value, bool):
            return "bool"
        if isinstance(value, (int, float)):
            return "number"
        if isinstance(value, str):
            return "text"
        raise Unsupported("the compiled struct has number, bool and text keys only")

    def of(self, value) -> str:
        kind = self.kind(value)
        if kind == "bool":
            return "true" if value else "false"
        if kind == "number":
            return repr(float(value))
        return self.text(value)

    def text(self, value) -> str:
        escaped = "".join(
            "\\" + char if char in '"\\' else char if char.isprintable() else f"\\u{{{ord(char):x}}}"
            for char in value)
        return f'"{escaped}"'
