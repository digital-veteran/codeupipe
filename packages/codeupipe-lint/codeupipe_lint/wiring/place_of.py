# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""place_of: the path and line where a step or a pipeline is written."""

import inspect
import os

__all__ = ["place_of"]


# cup: allow-plain shared by the Filters of this linter: it finds the source of a class or a function
def place_of(thing, module=None):
    """``(path, line)``. An object that has no source of its own has the first line of ``module``."""
    try:
        path, line = inspect.getsourcefile(thing), inspect.getsourcelines(thing)[1]
    except (OSError, TypeError):
        path, line = getattr(module, "__file__", None) or "<%s>" % getattr(thing, "__name__", "unknown"), 1
    here = os.getcwd() + os.sep
    return (path[len(here):] if path.startswith(here) else path), line
