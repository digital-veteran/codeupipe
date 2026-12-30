# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""KeyPredicate: what the shared cases (conformance/cases/key_predicate.json) do not show."""

import pytest

from codeupipe import KeyPredicate, Payload, Pipeline


class SetFilter:
    def __init__(self, key, value):
        self.key = key
        self.value = value

    def call(self, payload):
        return payload.insert(self.key, self.value)


def test_a_type_that_does_not_exist_is_refused_when_it_is_made():
    with pytest.raises(ValueError, match="no type 'integer'. The types are: null, bool, number, string, list, map"):
        KeyPredicate("price", "integer")


def test_it_prints_as_its_question():
    assert str(KeyPredicate("price", "number")) == "KeyPredicate(price, number)"
    assert str(KeyPredicate("price")) == "KeyPredicate(price)"


@pytest.mark.parametrize("value", [1, 1.5])
def test_an_int_and_a_float_are_numbers(value):
    assert KeyPredicate("price", "number").test(Payload({"price": value}))


def test_one_can_be_used_in_many_valves():
    has_price = KeyPredicate("price", "number")
    pipeline = Pipeline()
    pipeline.add_valve(has_price, SetFilter("a", 1))
    pipeline.add_valve(has_price, SetFilter("b", 2))
    assert pipeline.run(Payload({"price": 1})).to_dict() == {"price": 1, "a": 1, "b": 2}
