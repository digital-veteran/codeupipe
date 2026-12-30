// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
// NameComponentsFilter: the type name and the paths of each component, as in phase 1.
import assert from "node:assert/strict";
import { test } from "node:test";

import { Payload } from "codeupipe";

import { NameComponentsFilter } from "../src/name-components-filter.ts";

const BASE = { description: "", steps: [], hooks: [] };

test("each component gets the names and the paths of phase 1", () => {
  const out = new NameComponentsFilter().call(new Payload({
    directory: "src/pricing", components: [{ ...BASE, kind: "filter", name: "mark_bulk" }],
  }));
  assert.deepEqual(out.get("components"), [{
    ...BASE, kind: "filter", name: "mark_bulk", type_name: "MarkBulkFilter", kebab: "mark-bulk-filter",
    component_path: "src/pricing/mark-bulk-filter.ts", test_path: "tests/mark-bulk-filter.test.ts",
    import_path: "../src/pricing/mark-bulk-filter.ts",
  }]);
});

test("two components with one type name are refused", () => {
  assert.throws(() => new NameComponentsFilter().call(new Payload({
    directory: ".", components: [{ ...BASE, kind: "filter", name: "Discount" }, { ...BASE, kind: "filter", name: "DiscountFilter" }],
  })), /Two components are DiscountFilter: Discount and DiscountFilter/);
});

test("components beside the tests have paths of their own, also with a name that starts with Test", () => {
  const out = new NameComponentsFilter().call(new Payload({
    directory: "tests", components: [{ ...BASE, kind: "filter", name: "Discount" }, { ...BASE, kind: "filter", name: "TestDiscount" }],
  }));
  const files = out.get<Array<{ component_path: string; test_path: string }>>("components", []).flatMap((one) => [one.component_path, one.test_path]);
  assert.deepEqual(files, ["tests/discount-filter.ts", "tests/discount-filter.test.ts",
    "tests/test-discount-filter.ts", "tests/test-discount-filter.test.ts"]);
});

test("two components with one file are refused", () => {
  assert.throws(() => new NameComponentsFilter().call(new Payload({
    directory: ".", components: [{ ...BASE, kind: "filter", name: "HTTPGet" }, { ...BASE, kind: "filter", name: "HttpGet" }],
  })), /Two components have the file http-get-filter\.ts: HTTPGet and HttpGet/);
});
