# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""CheckWiringFilter: follow the keys of each pipeline from its first step to its last."""

from codeupipe import KeyPredicate, Payload
from codeupipe.core.valve import Valve

from .place_of import place_of
from .rules import KEY_NOT_GIVEN, KEY_OF_ANOTHER_TYPE, PIPELINE_NOT_CHECKED, make_finding


class CheckWiringFilter:
    """Filter (sync).

    Input keys: ``pipelines`` (from LoadPipelinesFilter), ``findings`` (list).
    Output keys: ``findings`` with CUP-W001, CUP-W002 and CUP-W003 appended,
    and ``unread``: how many conditions are Predicates of your own.

    Only a KeyPredicate can be read, on a step or in a Valve. The keys that a
    Filter in a Valve ensures do not count for later steps, because it can be
    skipped.
    """

    def call(self, payload: Payload) -> Payload:
        findings, unread = list(payload.get("findings", [])), []
        for target, pipeline, place in payload.get("pipelines"):
            if not pipeline.requires:
                findings.append(make_finding(place, PIPELINE_NOT_CHECKED, "%s has no requires" % target))
                continue
            found = []
            known = self.keys(pipeline.requires, unread)
            self.walk(pipeline, target, known, found, unread)
            self.compare("%s ensures" % type(pipeline).__name__, place, target,
                         self.keys(pipeline.ensures, unread), known, found)
            findings.extend(dict.fromkeys(found))  # a step that is used twice says the same once
        return payload.insert("findings", findings).insert("unread", len(unread))

    def walk(self, pipeline, target, known, found, unread):
        """Check each step, and put in ``known`` what it gives to the next."""
        for label, step, step_type in pipeline._steps:
            gated = isinstance(step, Valve)
            owner = step._inner if gated else step
            place = place_of(type(owner))
            requires = self.keys(getattr(owner, "requires", ()), unread)
            ensures = self.keys(getattr(owner, "ensures", ()), unread)
            # A Filter in a Valve runs only when the Predicate says yes, so it has the key that a
            # KeyPredicate asks for. The next steps do not.
            here = {**known, **self.keys([step._predicate_object], [])} if gated else known
            missing = self.compare("%s requires" % label, place, target, requires, here, found)
            known.update(missing)  # said once, not again at each later step
            if gated:
                # It ran or it did not, so a key that it can change to another type has no known type.
                known.update({key: None for key, kind in ensures.items() if key in known and known[key] != kind})
                continue
            if not step_type.endswith("tap"):  # a run goes on only when requires was true, but for a Tap
                known.update({key: kind for key, kind in requires.items() if kind})
            if step_type == "pipeline":
                self.walk(owner, target, known, found, unread)
                self.compare("%s ensures" % label, place, target, ensures, known, found)
            known.update(ensures)

    def keys(self, conditions, unread) -> dict:
        """``{key: type}`` of each KeyPredicate. The other conditions go to ``unread``."""
        unread.extend(one for one in conditions if not isinstance(one, KeyPredicate))
        return {one.key: one.type for one in conditions if isinstance(one, KeyPredicate)}

    def compare(self, who, place, target, keys, known, found) -> dict:
        """Report each key that is not known, or has another type. Gives those that are not known."""
        missing = {key: kind for key, kind in keys.items() if key not in known}
        for key in missing:
            found.append(make_finding(place, KEY_NOT_GIVEN,
                                      '%s "%s", and nothing before that in %s is sure to give it' % (who, key, target)))
        for key, kind in keys.items():
            if kind and known.get(key) and known[key] != kind:
                found.append(make_finding(place, KEY_OF_ANOTHER_TYPE, '%s "%s" as a %s, and before that in %s it is a %s' % (
                    who, key, kind, target, known[key])))
        return missing
