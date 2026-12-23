# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""KeyPredicate: is this key there, with this type?

The one Predicate that the library has. A tool can read which key it is
about, which it cannot do for a Predicate of your own.
"""

from typing import Any, Optional

__all__ = ["KeyPredicate"]

# The types of a Payload (conformance/API.md, "Payload").
_TYPES = {
    "null": type(None),
    "bool": bool,
    "number": (int, float),
    "string": str,
    "list": list,
    "map": dict,
}


class KeyPredicate:
    """True when the Payload has ``key`` and its value has the type ``type``.

    With no ``type`` the key is only there, also with a null value.
    """

    def __init__(self, key: str, type: Optional[str] = None):
        if type is not None and type not in _TYPES:
            raise ValueError(f"KeyPredicate has no type {type!r}. The types are: {', '.join(_TYPES)}.")
        self.key = key
        self.type = type

    def test(self, payload: Any) -> bool:
        if not payload.has(self.key):
            return False
        if self.type is None:
            return True
        value = payload.get(self.key)
        if self.type == "number" and isinstance(value, bool):
            return False  # true is not a number, though Python says that it is an int
        return isinstance(value, _TYPES[self.type])

    def __str__(self) -> str:
        return f"KeyPredicate({self.key})" if self.type is None else f"KeyPredicate({self.key}, {self.type})"
