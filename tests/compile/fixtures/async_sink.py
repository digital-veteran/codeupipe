"""Where the async steps of test_export_async record what they saw.

A module of its own, imported by its absolute name: static lowering re-emits
that import, so the compiled steps append to this same list. A list defined
in the test module would be copied into each compiled step instead.
"""

LOG = []
