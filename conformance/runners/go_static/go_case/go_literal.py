# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""GoLiteral: a JSON value as Go source."""


# cup: allow-plain a value written as Go source, for the steps of this runner
class GoLiteral:
    def of(self, value) -> str:
        """The value, in the shapes of a Payload: a number is a float64."""
        if value is None:
            return "nil"
        if isinstance(value, bool):
            return "true" if value else "false"
        if isinstance(value, (int, float)):
            return repr(float(value))
        if isinstance(value, str):
            return self.text(value)
        if isinstance(value, list):
            return "[]any{%s}" % ", ".join(self.of(item) for item in value)
        return "map[string]any{%s}" % ", ".join(f"{self.text(key)}: {self.of(item)}" for key, item in value.items())

    def text(self, value) -> str:
        escaped = "".join(
            "\\" + char if char in '"\\' else char if char.isprintable() else f"\\U{ord(char):08x}"
            for char in value)
        return f'"{escaped}"'
