// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import assert from "node:assert/strict";
import { test } from "node:test";

import { lintIn } from "./lint-in.ts";

const HEAD = `import * as conditions from "./conditions.ts";
import { KeyPredicate, Pipeline } from "codeupipe";
import { SHARED } from "./shared.ts";
const PRICE = [new KeyPredicate("price")];
`;
const CALL = "call(payload) { return payload; }";

/** The rules that are found on the one line `line` of a class. */
async function found(name: string, head: string, line: string, tail: string): Promise<string[]> {
  return (await lintIn({ [name]: `${HEAD}export class ${head} {\n${line}\n${tail}\n}\n` })).findings
    .filter((one) => one.rule === "CUP-I010").map((one) => `${one.line} ${one.message.split(". ").slice(0, 2).join(". ")}`);
}

test("CUP-I010: a name that is nearly requires or ensures, with a Predicate", async () => {
  const say = (name: string, side: string) => [`6 \`${name}\` is not read, so this step contract is never checked. The name is \`${side}\``];
  const cases: Array<[string, string, string]> = [
    ['require = [new KeyPredicate("n")];', "require", "requires"],
    ["readonly ensure = PRICE;", "ensure", "ensures"],
    ["ensurse = [...PRICE];", "ensurse", "ensures"],
    ["#requires = PRICE;", "#requires", "requires"],
    ["Requires = PRICE;", "Requires", "requires"],
    ['requirements = [new conditions.HasPredicate("n")];', "requirements", "requires"],
    ['constructor(key) { this.required = [new KeyPredicate(key)]; }', "required", "requires"],
    ["require = SHARED;", "require", "requires"],
  ];
  for (const [line, name, side] of cases) {
    assert.deepEqual(await found("discount-filter.ts", "DiscountFilter", line, CALL), say(name, side), line);
  }
  assert.equal((await found("order-pipeline.ts", "OrderPipeline extends Pipeline", "ensure = SHARED;", "")).length, 1);
  assert.equal((await found("audit-tap.ts", "AuditTap", "require = SHARED;", "observe(payload) {}")).length, 1);
});

test("CUP-I010: a contract on a Predicate or a Hook, and a static one", async () => {
  assert.deepEqual(await found("bulk-predicate.ts", "BulkPredicate", "requires = PRICE;", "test(payload) { return true; }"),
    ["6 A Predicate has no step contract, so `requires` is never checked. The Pipeline reads `requires` and `ensures` from a Filter, from a Pipeline, and `requires` from a Tap (conformance/API.md, \"Step contracts\")"]);
  assert.match((await found("watch-hook.ts", "WatchHook extends Hook", "ensures = PRICE;", ""))[0] ?? "", /A Hook has no step contract/);
  assert.match((await found("discount-filter.ts", "DiscountFilter", "static requires = PRICE;", CALL))[0] ?? "", /`static requires` is not read/);
});

test("CUP-I010: what is right, and what is a setting, is not flagged", async () => {
  for (const line of ["requires = PRICE;", "ensures = SHARED;", 'required = ["name", "email"];', "requiredKeys = SHARED;", "condition = PRICE[0];",
    "constructor(require) { this.require = require; }", 'constructor() { this.requires = [new KeyPredicate("n")]; }', "requireLogin = true;"]) {
    assert.deepEqual(await found("discount-filter.ts", "DiscountFilter", line, CALL), [], line);
  }
  assert.deepEqual(await found("role-predicate.ts", "RolePredicate", "constructor(requires) { this.requires = requires; }", "test(payload) { return true; }"), []);
});

test("CUP-I010: it fails the run, and a comment allows it", async () => {
  const files = (comment: string) => ({ "a-filter.ts": `${HEAD}export class AFilter {\n  require = PRICE;${comment}\n  ${CALL}\n}\n` });
  assert.equal((await lintIn(files(""))).exitCode, 1);
  const allowed = await lintIn(files(" // cup: allow-unchecked-contract another tool reads it"));
  assert.deepEqual([allowed.found, allowed.suppressed], [[], 1]);
});
