# Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
"""ReadLayoutFilter: the layout file, as data."""

import json
import pathlib
import re

from codeupipe import Payload

from .refusal import Refusal

# A file with aliases of aliases can be small and stand for more values than the memory has.
MOST_VALUES = 100_000
DEEPEST = 50

# The types of YAML 1.2, as in the other languages: PyYAML reads On, No and 2026-01-02 as YAML 1.1 does.
TYPES = (
    ("bool", r"^(?:true|True|TRUE|false|False|FALSE)$", "tTfF"),
    ("null", r"^(?:~|null|Null|NULL|)$", ["~", "n", "N", ""]),
    ("int", r"^[-+]?[0-9]+$", "-+0123456789"),
    ("float", r"^[-+]?(?:\.[0-9]+|[0-9]+(?:\.[0-9]*)?)(?:[eE][-+]?[0-9]+)?$", "-+.0123456789"),
)


class ReadLayoutFilter:
    """Filter (sync).

    Input keys: ``root``, ``layout_path`` (relative to the root).
    Output keys: ``layout`` (a dict). JSON is read with the standard library;
    YAML needs PyYAML (``codeupipe-add[layout]``), and has the types of
    YAML 1.2. A file that cannot be read, that is too large or too deep with
    its aliases written out, or that is not a mapping, is refused with exit
    code 2.
    """

    def call(self, payload: Payload) -> Payload:
        path = payload.get("layout_path")
        try:
            text = (pathlib.Path(payload.get("root")) / path).read_text(encoding="utf-8")
        except OSError as error:
            raise Refusal(2, "The layout %s cannot be read: %s" % (path, error.strerror or error))
        try:
            layout = json.loads(text, object_pairs_hook=lambda pairs: self._unique(path, pairs))
        except json.JSONDecodeError:
            layout = self._yaml(path, text)
        except RecursionError:
            raise self._too_deep(path)
        self._measure(path, layout, 0, {})
        if not isinstance(layout, dict):
            raise Refusal(2, "The layout %s is not a mapping. It starts with keys such as lang: and components:."
                          % path)
        return payload.insert("layout", layout)

    def _yaml(self, path, text):
        try:
            import yaml
        except ImportError:
            raise Refusal(2, "The layout %s is YAML, and reading YAML needs PyYAML: "
                             "pip install 'codeupipe-add[layout]'. A layout in JSON needs nothing." % path)
        unique = self._unique

        # A YAML reader keeps the last of two equal keys with no message; a layout refuses them.
        class UniqueKeyLoader(yaml.SafeLoader):
            def construct_mapping(self, node, deep=False):
                pairs = [(self.construct_object(key, deep=deep), self.construct_object(value, deep=deep))
                         for key, value in node.value]
                return unique("%s, line %d" % (path, node.start_mark.line + 1), pairs)

        # A list of its own: the loader of PyYAML does not change for the rest of the program.
        UniqueKeyLoader.yaml_implicit_resolvers = {}
        for name, pattern, first in TYPES:
            UniqueKeyLoader.add_implicit_resolver("tag:yaml.org,2002:" + name, re.compile(pattern), list(first))
        UniqueKeyLoader.add_constructor(yaml.resolver.BaseResolver.DEFAULT_MAPPING_TAG,
                                        UniqueKeyLoader.construct_mapping)
        try:
            return yaml.load(text, Loader=UniqueKeyLoader)
        except RecursionError:
            raise self._too_deep(path)
        except (yaml.YAMLError, ValueError) as error:
            raise Refusal(2, "The layout %s cannot be read: %s" % (path, error))

    def _unique(self, where, pairs):
        mapping = {}
        for key, value in pairs:
            if isinstance(key, (dict, list)):
                raise Refusal(2, "The layout %s has a key that is a list or a mapping. A key is a text." % where)
            if key in mapping:
                raise Refusal(2, "The layout %s has the key %s two times in one mapping. Keep one." % (where, key))
            mapping[key] = value
        return mapping

    def _measure(self, path, value, depth, sizes):
        """How many values ``value`` stands for, with each alias written out. ``sizes`` has each list and mapping
        that is measured already, so the time does not grow with the aliases."""
        if depth > DEEPEST:
            raise self._too_deep(path)
        if not isinstance(value, (dict, list)):
            return 1
        if id(value) not in sizes:
            inner = value.values() if isinstance(value, dict) else value
            sizes[id(value)] = 1 + sum(self._measure(path, one, depth + 1, sizes) for one in inner)
        if sizes[id(value)] > MOST_VALUES:
            raise Refusal(2, "The layout %s cannot be read: it stands for more than %d values." % (path, MOST_VALUES))
        return sizes[id(value)]

    def _too_deep(self, path):
        return Refusal(2, "The layout %s cannot be read: it is more than %d levels deep." % (path, DEEPEST))
