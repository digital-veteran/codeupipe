# Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
import sys

import pytest

from codeupipe import Payload
from codeupipe_add.read_layout_filter import ReadLayoutFilter
from codeupipe_add.refusal import Refusal


def read(root, name):
    return ReadLayoutFilter().call(Payload({"root": str(root), "layout_path": name})).get("layout")


def test_a_layout_in_json_is_read_with_the_standard_library(tmp_path, monkeypatch):
    monkeypatch.setitem(sys.modules, "yaml", None)
    (tmp_path / "cup.layout.json").write_text('{"lang": "python", "components": []}')
    assert read(tmp_path, "cup.layout.json") == {"lang": "python", "components": []}


def test_a_layout_in_yaml_is_read(tmp_path):
    (tmp_path / "cup.layout.yaml").write_text("lang: python\ncomponents:\n  - kind: filter\n    name: Discount\n")
    assert read(tmp_path, "cup.layout.yaml") == {"lang": "python",
                                                 "components": [{"kind": "filter", "name": "Discount"}]}


def test_a_yaml_layout_with_no_yaml_reader_says_what_to_install(tmp_path, monkeypatch):
    monkeypatch.setitem(sys.modules, "yaml", None)
    (tmp_path / "cup.layout.yaml").write_text("lang: python\n")
    with pytest.raises(Refusal) as refused:
        read(tmp_path, "cup.layout.yaml")
    assert refused.value.exit_code == 2 and "codeupipe-add[layout]" in str(refused.value)


@pytest.mark.parametrize("text, wanted", [
    (None, "cannot be read"),
    ("- kind: filter\n", "mapping"),
    ("lang: [python\n", "cannot be read"),
    ("lang: python\ncomponents:\n  - kind: filter\n    name: A\n    description: One.\n    description: Two.\n",
     "description two times"),
    ('{"lang": "python", "lang": "go"}', "lang two times"),
    ("[a, b]: c\n", "a key that is a list"),
    ("components: &all [*all]\n", "more than 50 levels deep"),
    ("a: " + "[" * 60 + "]" * 60, "more than 50 levels deep"),
    ("a: " + "[" * 100000 + "]" * 100000, "more than 50 levels deep"),
    ('{"a": ' + "[" * 100000 + "]" * 100000 + "}", "more than 50 levels deep"),
    ("a0: &a0 [x, x, x, x, x, x, x, x, x, x]\n" + "".join(
        "a%d: &a%d [%s]\n" % (i, i, ", ".join(["*a%d" % (i - 1)] * 10)) for i in range(1, 30)), "more than 100000 values"),
])
def test_a_file_that_cannot_be_read_or_is_not_a_mapping_is_refused(tmp_path, text, wanted):
    if text is not None:
        (tmp_path / "cup.layout.yaml").write_text(text)
    with pytest.raises(Refusal) as refused:
        read(tmp_path, "cup.layout.yaml")
    assert refused.value.exit_code == 2 and wanted in str(refused.value)


def test_the_types_are_those_of_yaml_1_2(tmp_path):
    (tmp_path / "cup.layout.yaml").write_text(
        "names: [On, off, Yes, no, 2026-01-02, 1:30]\nothers: [true, FALSE, null, ~, 12, -1.5]\nempty:\n")
    assert read(tmp_path, "cup.layout.yaml") == {"names": ["On", "off", "Yes", "no", "2026-01-02", "1:30"],
                                                 "others": [True, False, None, None, 12, -1.5], "empty": None}


def test_the_loader_of_pyyaml_does_not_change_for_the_rest_of_the_program(tmp_path):
    import yaml
    (tmp_path / "cup.layout.yaml").write_text("lang: python\n")
    read(tmp_path, "cup.layout.yaml")
    assert yaml.safe_load("a: On") == {"a": True}
