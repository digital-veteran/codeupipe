// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// KeyPredicate: what the shared cases (conformance/cases/key_predicate.json) do not show.
import assert from "node:assert/strict";
import { test } from "node:test";

import { KeyPredicate } from "../src/index.ts";
import type { KeyType } from "../src/index.ts";

test("a type that does not exist is refused when it is made", () => {
  assert.throws(() => new KeyPredicate("price", "integer" as KeyType), /no type integer\. The types are: null, bool, number, string, list, map/);
});

test("it prints as its question", () => {
  assert.equal(String(new KeyPredicate("price", "number")), "KeyPredicate(price, number)");
  assert.equal(String(new KeyPredicate("price")), "KeyPredicate(price)");
});
