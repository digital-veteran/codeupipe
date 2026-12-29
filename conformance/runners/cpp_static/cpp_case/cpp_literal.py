# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CppLiteral: a JSON value as C++ source."""


# cup: allow-plain a value written as C++ source, for the steps of this runner
class CppLiteral:
    def __init__(self, value_type="codeupipe::Value"):
        self.value_type = value_type

    def of(self, value) -> str:
        """The value, as a literal of C++ where it has one."""
        if value is None:
            return "nullptr"
        if isinstance(value, bool):
            return "true" if value else "false"
        if isinstance(value, (int, float)):
            return repr(value)
        if isinstance(value, str):
            return self.text(value)
        if isinstance(value, list):
            return "%s::List{%s}" % (self.value_type, ", ".join(self.value(item) for item in value))
        return "%s::Map{%s}" % (self.value_type, ", ".join(
            "{%s, %s}" % (self.text(key), self.value(item)) for key, item in value.items()))

    def value(self, value) -> str:
        """The value, as a Value."""
        return f"{self.value_type}({self.of(value)})"

    def text(self, value) -> str:
        plain = {'"': '\\"', "\\": "\\\\", "\n": "\\n", "\t": "\\t", "\r": "\\r"}
        return '"%s"' % "".join(plain.get(char) or (char if ord(char) >= 32 else f"\\{ord(char):03o}")
                                for char in value)
