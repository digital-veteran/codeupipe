# Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
import pytest

from codeupipe import Payload
from codeupipe_add.plan_files_filter import PlanFilesFilter
from codeupipe_add.refusal import Refusal


def plan(directory):
    out = PlanFilesFilter().call(Payload({"directory": directory, "snake": "discount_filter"}))
    return out.get("component_path"), out.get("test_path"), out.get("module")


def test_the_component_goes_in_the_directory_and_the_test_in_tests():
    assert plan(".") == ("discount_filter.py", "tests/test_discount_filter.py", "discount_filter")
    assert plan("src/pricing") == ("src/pricing/discount_filter.py", "tests/test_discount_filter.py",
                                   "src.pricing.discount_filter")
    assert plan("./src/") == ("src/discount_filter.py", "tests/test_discount_filter.py", "src.discount_filter")


@pytest.mark.parametrize("directory, part", [("src/my-dir", "my-dir"), ("src/class/tax", "class"), ("3d", "3d"),
                                             ("../other", "..")])
def test_a_directory_that_an_import_cannot_name_is_refused(directory, part):
    with pytest.raises(Refusal) as refused:
        plan(directory)
    assert refused.value.exit_code == 2 and "%s cannot be a part of an import" % part in str(refused.value)
