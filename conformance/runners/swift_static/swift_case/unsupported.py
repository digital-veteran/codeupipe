"""The error that says "this target cannot express this case"."""


class Unsupported(Exception):
    """The target cannot express the case. The message is the reason."""
