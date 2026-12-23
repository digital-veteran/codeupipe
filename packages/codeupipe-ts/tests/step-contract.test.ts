// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// Step contracts. The shared rules are in conformance/cases/contract.json;
// these are the rules that a case cannot say.
import assert from "node:assert/strict";
import { test } from "node:test";

import { Hook, KeyPredicate, Payload, Pipeline, State, StepContractError } from "../src/index.ts";
import type { Filter, Predicate, Tap } from "../src/index.ts";

const N = new KeyPredicate("n", "number");

class StepFilter implements Filter {
  readonly requires: readonly Predicate[];
  readonly ensures: readonly Predicate[];

  constructor(requires: readonly Predicate[] = [], ensures: readonly Predicate[] = []) {
    this.requires = requires;
    this.ensures = ensures;
  }

  call(payload: Payload): Payload {
    return payload.insert("ran", true);
  }
}

class AsyncPredicate {
  async test(): Promise<boolean> {
    return false;
  }
}

class SeenHook extends Hook {
  readonly seen: string[] = [];
  override before(step: string | null): void { this.seen.push(`before:${step ?? ""}`); }
  override after(step: string | null): void { this.seen.push(`after:${step ?? ""}`); }
  override onError(step: string | null): void { this.seen.push(`error:${step ?? ""}`); }
}

function pipelineOf(...steps: Filter[]): Pipeline {
  const pipeline = new Pipeline();
  for (const step of steps) pipeline.addFilter(step);
  return pipeline;
}

const failure = (run: Promise<unknown>): Promise<unknown> => run.then(() => assert.fail("it did not fail"), (error) => error);

test("the error names the step, the side and the condition, and not the value", async () => {
  const error = await failure(pipelineOf(new StepFilter(), new StepFilter([N])).run(new Payload({ n: "secret" })));
  assert.ok(error instanceof StepContractError && error instanceof Error);
  assert.deepEqual([error.name, error.step, error.side, error.condition],
    ["StepContractError", "StepFilter#2", "requires", "KeyPredicate(n, number)"]);
  assert.equal(error.message, "StepFilter#2 requires KeyPredicate(n, number)");
});

test("a KeyPredicate knows the types of a Payload", () => {
  const values: Record<string, unknown> = { null: null, bool: false, number: 0, string: "", list: [], map: {} };
  for (const type of ["null", "bool", "number", "string", "list", "map"] as const) {
    for (const [name, value] of Object.entries(values)) {
      assert.equal(new KeyPredicate("k", type).test(new Payload({ k: value })), name === type, `${name} as ${type}`);
    }
    assert.equal(new KeyPredicate("k", type).test(new Payload()), false);
  }
  assert.equal(new KeyPredicate("k").test(new Payload({ k: null })), true);
  assert.throws(() => new KeyPredicate("k", "int" as "number"), /KeyPredicate has no type int\. The types are: null, bool/);
});

test("the contract of a class is a property, and one about a setting is made in the constructor", async () => {
  class DoubleFilter implements Filter {
    readonly requires;
    readonly ensures = [N];
    readonly key: string;
    constructor(key: string) {
      this.key = key;
      this.requires = [new KeyPredicate(key, "number")];
    }
    call(payload: Payload): Payload {
      return payload.insert("n", payload.get(this.key, 0) * 2);
    }
  }
  const pipeline = pipelineOf(new DoubleFilter("m"));
  assert.deepEqual((await pipeline.run(new Payload({ m: 2 }))).toDict(), { m: 2, n: 4 });
  await assert.rejects(pipeline.run(new Payload()), { message: "DoubleFilter requires KeyPredicate(m, number)" });
});

test("an async Filter is checked before it starts and after it ends", async () => {
  class SlowFilter implements Filter {
    readonly requires = [new KeyPredicate("on")];
    readonly ensures = [N];
    async call(payload: Payload): Promise<Payload> {
      await null;
      return payload.insert("n", payload.get("give"));
    }
  }
  const pipeline = pipelineOf(new SlowFilter());
  assert.equal((await pipeline.run(new Payload({ on: 1, give: 1 }))).get("n"), 1);
  await assert.rejects(pipeline.run(new Payload({ give: 1 })), { message: "SlowFilter requires KeyPredicate(on)" });
  await assert.rejects(pipeline.run(new Payload({ on: 1, give: "x" })), { message: "SlowFilter ensures KeyPredicate(n, number)" });
});

test("a Pipeline states its contract as a class, or it is set after the steps", async () => {
  class OrderPipeline extends Pipeline {
    override requires = [N];
    override ensures = [new KeyPredicate("total")];
  }
  const typed = new OrderPipeline();
  await assert.rejects(typed.run(new Payload()), { message: "OrderPipeline requires KeyPredicate(n, number)" });
  await assert.rejects(typed.run(new Payload({ n: 1 })), { message: "OrderPipeline ensures KeyPredicate(total)" });

  const pipeline = pipelineOf(new StepFilter());
  await pipeline.run(new Payload());
  pipeline.requires = [N];
  await assert.rejects(pipeline.run(new Payload()), { message: "Pipeline requires KeyPredicate(n, number)" });
  pipeline.requires = [];
  await pipeline.run(new Payload());
});

test("a false ensures of the pipeline is not a failure of its last step", async () => {
  const pipeline = pipelineOf(new StepFilter());
  pipeline.ensures = [N];
  pipeline.observe({ timing: true });
  const hook = new SeenHook();
  pipeline.useHook(hook);
  const state = new State();
  await assert.rejects(pipeline.run(new Payload(), state), StepContractError);
  assert.deepEqual(hook.seen, ["before:", "before:StepFilter", "after:StepFilter", "error:"]);
  assert.deepEqual(state.executed, ["StepFilter"]);
});

test("the caller's Payload is not changed by a run that fails", async () => {
  const input = new Payload({ a: 1 });
  await assert.rejects(pipelineOf(new StepFilter([], [N])).run(input), StepContractError);
  assert.deepEqual(input.toDict(), { a: 1 });
});

test("the lists of a step are read once, when it is added", async () => {
  const conditions: Predicate[] = [];
  const pipeline = pipelineOf(new StepFilter(conditions));
  conditions.push(N);
  await pipeline.run(new Payload());
});

test("a list with something that is not a sync Predicate is refused when the step is added", () => {
  const wrong: Array<[unknown, RegExp]> = [
    [N, /StepFilter\.requires is a list of Predicates/],
    [null, /StepFilter\.requires is a list of Predicates/],
    [[() => true], /takes Predicates, objects with test\(payload\)\. The value that was given \(a function\)/],
    [[KeyPredicate], /\(a function\) is not one/],
    [[undefined], /\(undefined\) is not one/],
    [[{}], /\(a Object\) is not one/],
    [[new AsyncPredicate()], /takes sync Predicates\. The test of AsyncPredicate is async/],
  ];
  for (const [given, message] of wrong) {
    const step = new StepFilter(given as Predicate[]);
    assert.throws(() => new Pipeline().addFilter(step), { name: "TypeError", message });
    assert.throws(() => new Pipeline().addValve(N, step), { name: "TypeError", message });
  }
  const inner = new Pipeline();
  inner.ensures = N as unknown as Predicate[];
  assert.throws(() => new Pipeline().addPipeline(inner), /Pipeline\.ensures is a list of Predicates/);
});

test("a condition that gives a promise fails the step, because a promise is never false", async () => {
  const later = { test: () => Promise.resolve(false) } as unknown as Predicate;
  await assert.rejects(pipelineOf(new StepFilter([later])).run(new Payload()), { name: "TypeError", message: /whose test is async/ });
});

test("a Tap with ensures is refused", () => {
  class PromiseTap {
    readonly ensures = [N];
    observe(): void {}
  }
  assert.throws(() => new Pipeline().addTap(new PromiseTap() as unknown as Tap), /PromiseTap is a Tap, and a Tap has no ensures/);
});

test("a type of your own can have step contracts with Predicates of your own", async () => {
  class Order {
    readonly price: number;
    constructor(price: number) { this.price = price; }
    copy(): Order { return new Order(this.price); }
  }
  class HasPricePredicate implements Predicate<Order> {
    test(order: Order): boolean { return order.price > 0; }
  }
  class SaveFilter implements Filter<Order> {
    readonly requires = [new HasPricePredicate()];
    call(order: Order): Order { return order; }
  }
  const pipeline = new Pipeline<Order>();
  pipeline.addFilter(new SaveFilter());
  await pipeline.run(new Order(1));
  await assert.rejects(pipeline.run(new Order(0)), { message: "SaveFilter requires HasPricePredicate" });
});
