# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""SwiftLiteral: a JSON value as Swift source."""

from .unsupported import Unsupported


# cup: allow-plain a value written as Swift source, for the steps of this runner
class SwiftLiteral:
    def of(self, value) -> str:
        if value is None:
            return "nil"
        if isinstance(value, bool):
            return "true" if value else "false"
        if isinstance(value, (int, float)):
            return repr(value)
        if isinstance(value, str):
            return self.text(value)
        if isinstance(value, list):
            return "[%s]" % ", ".join(self.of(item) for item in value)
        return "[%s]" % (", ".join(f"{self.text(key)}: {self.of(item)}" for key, item in value.items()) or ":")

    def text(self, value) -> str:
        if any(0xD800 <= ord(char) < 0xE000 for char in value):
            raise Unsupported("a string of Swift has no half of a surrogate pair")
        return '"%s"' % "".join(f"\\{char}" if char in '"\\' else char if " " <= char <= "~"
                                else f"\\u{{{ord(char):x}}}" for char in value)
