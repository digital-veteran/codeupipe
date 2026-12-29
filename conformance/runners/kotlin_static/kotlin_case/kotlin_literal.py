# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""KotlinLiteral: a JSON value as Kotlin source."""


# cup: allow-plain a value written as Kotlin source, for the steps of this runner
class KotlinLiteral:
    def of(self, value) -> str:
        if value is None:
            return "null"
        if isinstance(value, bool):
            return "true" if value else "false"
        if isinstance(value, (int, float)):
            return repr(value)
        if isinstance(value, str):
            return self.text(value)
        if isinstance(value, list):
            return "listOf<Any?>(%s)" % ", ".join(self.of(item) for item in value)
        return "mapOf<String, Any?>(%s)" % ", ".join(
            f"{self.text(key)} to {self.of(item)}" for key, item in value.items())

    def text(self, value) -> str:
        units = value.encode("utf-16-be")
        chars = [chr(int.from_bytes(units[i:i + 2], "big")) for i in range(0, len(units), 2)]
        return '"%s"' % "".join(f"\\{char}" if char in '"\\$' else char if " " <= char <= "~"
                                else f"\\u{ord(char):04x}" for char in chars)
