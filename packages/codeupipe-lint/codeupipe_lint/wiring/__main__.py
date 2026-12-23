# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""``python -m codeupipe_lint.wiring [--strict] [--disable RULE] [--config FILE] [--rules] [module:name ...]``

With no pipelines, they come from ``lint.pipelines`` in ``cup.config.json``.

Exit code: 0 clean or warnings only, 1 warnings with ``--strict``, 2 a pipeline could not be loaded or the
config cannot be used.
"""

import argparse
import sys

from codeupipe.config import DEFAULT_NAME, ConfigError, load_config

from ..rule_ids import unknown_rules
from .lint_pipeline import lint_pipelines
from .rules import RULES


# cup: allow-plain the entry of the program: it reads the arguments, runs the pipeline and prints the result
def main(argv=None) -> int:
    parser = argparse.ArgumentParser(prog="python -m codeupipe_lint.wiring",
                                     description="Does each step get the keys that it requires? "
                                                 "(packages/codeupipe-lint/README.md)")
    parser.add_argument("pipelines", nargs="*", metavar="module:name",
                        help="a Pipeline, a function that builds one, or a named Pipeline type")
    parser.add_argument("--disable", action="append", metavar="RULE",
                        help="switch this rule off (repeatable), e.g. CUP-W003")
    parser.add_argument("--strict", action="store_true", help="a warning fails the run")
    parser.add_argument("--config", metavar="FILE", help="read the pipelines from FILE, not %s" % DEFAULT_NAME)
    parser.add_argument("--rules", action="store_true", help="list the rule ids and exit")
    args = parser.parse_args(argv)
    if args.rules:
        for rule, slug in sorted(RULES.items()):
            print("%s  %s" % (rule, slug))
        return 0
    targets, disable = args.pipelines, args.disable
    if not targets:
        try:
            lint = (load_config(args.config) or {}).get("lint", {})
        except ConfigError as error:
            print("error: %s" % error, file=sys.stderr)
            return 2
        targets, disable = lint.get("pipelines"), args.disable or lint.get("disable")
    if not targets:
        parser.error("give at least one module:name, or list them under lint.pipelines in %s" % DEFAULT_NAME)
    unknown = unknown_rules(disable or ())
    if unknown:
        print("error: no such rule: %s (the rules are listed by --rules of each linter)" % ", ".join(unknown),
              file=sys.stderr)
        return 2
    out = lint_pipelines(targets, disable, strict=args.strict)
    print(out.get("report"))
    if out.get("unread"):
        print("Not read: %d condition%s that %s not a KeyPredicate." % (
            (out.get("unread"),) + (("", "is") if out.get("unread") == 1 else ("s", "are"))))
    if out.get("error_report"):
        print(out.get("error_report"), file=sys.stderr)
    return out.get("exit_code")


if __name__ == "__main__":
    sys.exit(main())
