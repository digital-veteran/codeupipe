# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""RustLiteral: a JSON value as Rust source."""


# cup: allow-plain a value written as Rust source, for the steps of this runner
class RustLiteral:
    def kind(self, value) -> str:
        """The type of the field that holds it: null, a list and an object are any value."""
        if isinstance(value, bool):
            return "bool"
        if isinstance(value, (int, float)):
            return "number"
        if isinstance(value, str):
            return "text"
        return "any"

    def of(self, value) -> str:
        kind = self.kind(value)
        if kind == "bool":
            return "true" if value else "false"
        if kind == "number":
            return repr(float(value))
        if kind == "text":
            return self.text(value)
        if value is None:
            return "Value::Null"
        if isinstance(value, list):
            return f"Value::List(vec![{', '.join(self.any(item) for item in value)}])"
        if not value:
            return "Value::Map(Map::new())"
        pairs = ", ".join(f"({self.text(key)}, {self.any(item)})" for key, item in value.items())
        return f"Value::Map(Map::from([{pairs}]))"

    def any(self, value) -> str:
        """The same value as a ``Value``."""
        return self.of(value) if self.kind(value) == "any" else f"Value::from({self.of(value)})"

    def text(self, value) -> str:
        escaped = "".join(
            "\\" + char if char in '"\\' else char if char.isprintable() else f"\\u{{{ord(char):x}}}"
            for char in value)
        return f'"{escaped}"'
