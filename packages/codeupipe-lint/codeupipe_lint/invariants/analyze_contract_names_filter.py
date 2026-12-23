# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""AnalyzeContractNamesFilter: CUP-I010, a step contract that no run checks.

The Pipeline reads ``requires`` and ``ensures`` from a step. A step with
``require`` works, with no check and no message. Flagged:

* an attribute with a name that is nearly ``requires`` or ``ensures``, when
  its value has a Predicate: ``require = (KeyPredicate("n"),)``;
* ``require`` or ``ensure`` on a Filter, a Tap or a Pipeline, when its value
  is a name that the file imports, which this linter does not follow;
* ``requires`` or ``ensures`` on a Predicate or a Hook: they have none.

A setting such as ``required = ("name", "email")`` is not flagged: its value
has no Predicate.
"""

import ast
import difflib

from codeupipe import Payload

from .primitive_kind import primitive_kind
from .rules import CONTRACT_NOT_CHECKED, make_finding

_SIDES = ("requires", "ensures")
_NO_CONTRACT = {"predicate": "Predicate", "Hook": "Hook"}


class AnalyzeContractNamesFilter:
    """Filter (sync).

    Input keys: ``trees`` ({path: ast.Module}), ``findings`` (list).
    Output keys: ``findings`` with CUP-I010 findings appended.
    """

    def call(self, payload: Payload) -> Payload:
        findings = list(payload.get("findings", []))
        for path, tree in payload.get("trees", {}).items():
            names = {target.id: node.value for node in tree.body for target in self.targets(node)
                     if isinstance(target, ast.Name)}
            imported = {one.asname or one.name for node in tree.body if isinstance(node, ast.ImportFrom)
                        for one in node.names}
            for node, name, value, kind in self.attributes(tree):
                what = self.problem(name, value, kind, names, imported)
                if what:
                    findings.append(make_finding(path, node.lineno, node.col_offset + 1, CONTRACT_NOT_CHECKED, what))
        return payload.insert("findings", findings)

    def problem(self, name, value, kind, names, imported):
        """What is wrong with this attribute, or None."""
        shown = self.has_predicate(value, names)
        if name in _SIDES:
            if shown and kind in _NO_CONTRACT:
                return "A %s has no step contract, so `%s` is never checked" % (_NO_CONTRACT[kind], name)
            return None
        near = difflib.get_close_matches(name.strip("_").lower(), _SIDES, n=1, cutoff=0.8)
        if not near:
            return None
        from_elsewhere = (isinstance(value, ast.Name) and value.id in imported
                          and name in ("require", "ensure") and kind in ("Filter", "Tap", "Pipeline"))
        if shown or from_elsewhere:
            return "`%s` is not read, so this step contract is never checked. The name is `%s`" % (name, near[0])
        return None

    def attributes(self, tree):
        """``(node, name, value, kind)`` for each attribute that is set: in the body of a class, or as ``x.name = ..``.
        ``kind`` is the primitive that has it, when that is known."""
        found = []
        self.collect(tree, None, found)
        return found

    def collect(self, node, owner, found):
        for child in ast.iter_child_nodes(node):
            kind = primitive_kind(child) if isinstance(child, ast.ClassDef) else owner
            for target in self.targets(child):
                if isinstance(target, ast.Name) and isinstance(node, ast.ClassDef):
                    found.append((child, target.id, child.value, owner))
                elif isinstance(target, ast.Attribute):
                    own = isinstance(target.value, ast.Name) and target.value.id == "self"
                    found.append((child, target.attr, child.value, owner if own else None))
            self.collect(child, kind, found)

    def targets(self, node):
        if isinstance(node, ast.Assign):
            return node.targets
        if isinstance(node, ast.AnnAssign) and node.value is not None:
            return [node.target]
        return []

    def has_predicate(self, value, names, seen=()):
        """Does this value make a Predicate, itself or through a name of this file?"""
        for node in ast.walk(value):
            if isinstance(node, ast.Call):
                called = node.func.attr if isinstance(node.func, ast.Attribute) else getattr(node.func, "id", "")
                if called.endswith("Predicate"):
                    return True
            elif isinstance(node, ast.Name) and node.id in names and node.id not in seen:
                if self.has_predicate(names[node.id], names, (*seen, node.id)):
                    return True
        return False
