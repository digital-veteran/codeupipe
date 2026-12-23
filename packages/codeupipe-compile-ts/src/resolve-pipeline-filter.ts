// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
import { basename } from "node:path";

import type { Filter, Payload } from "codeupipe";
import ts from "typescript";

import { CompileRefusal } from "./compile-refusal.ts";
import { findClass, loadSource } from "./source-files.ts";
import type { ClassRef } from "./source-files.ts";
import { conditionsOf, contractOfProperties, isKeyPredicate, isSide, keyTestOf } from "./step-contract.ts";
import type { ContractPlan, KeyTest, Made, PipelineContract, StepPlan } from "./step-plan.ts";

function extendsPipeline(node: ts.ClassDeclaration): boolean {
  return (node.heritageClauses ?? []).some((clause) => clause.token === ts.SyntaxKind.ExtendsKeyword
    && clause.types.some((type) => type.expression.getText() === "Pipeline"));
}

/** The options of `this.observe(...)`, as the pipeline reads them. */
function observeOptions(argument: ts.Expression | undefined, where: string): { timing: boolean; lineage: boolean } {
  const options = { timing: true, lineage: false };
  if (argument === undefined) return options;
  const properties = ts.isObjectLiteralExpression(argument) ? [...argument.properties] : [undefined];
  for (const property of properties) {
    const name = property !== undefined && ts.isPropertyAssignment(property) ? property.name.getText() : undefined;
    const value = property !== undefined && ts.isPropertyAssignment(property) ? property.initializer.kind : undefined;
    if ((name !== "timing" && name !== "lineage") || (value !== ts.SyntaxKind.TrueKeyword && value !== ts.SyntaxKind.FalseKeyword)) {
      throw new CompileRefusal(where, `the options of observe are not literals (\`${argument.getText()}\`)`,
        "Write this.observe({ timing: true }), with true or false");
    }
    options[name] = value === ts.SyntaxKind.TrueKeyword;
  }
  return options;
}

/** What the pipeline class says besides its steps. */
type Outer = { hooks: string[]; timing: boolean };

/**
 * Reads a pipeline class and lists its steps.
 *
 * The class extends `Pipeline`. Its constructor calls `super()` and then
 * only adds steps: `this.addFilter(new X(...))`, `this.addValve(new P(...),
 * new F(...))`, `this.addTap(new T(...))`, `this.addPipeline(new Inner())`.
 * `this.useHook(new H(...))` and `this.observe({ timing })` are read too, and
 * the step contract: `requires = [...]` in the class, or `this.requires = [...]`.
 *
 * Input keys: `file`, `className`.
 * Output keys: `steps` (a list of StepPlan), `hooks` (the class names of the
 * Hooks), `timing` (whether the pipeline turns timing on), `contract` (its
 * step contract).
 */
export class ResolvePipelineFilter implements Filter {
  call(payload: Payload): Payload {
    const file = payload.get<string>("file") ?? "";
    const className = payload.get<string>("className") ?? "";
    const pipeline = findClass(loadSource(file), className, `${basename(file)}:${className}`);
    const outer: Outer = { hooks: [], timing: false };
    const { steps, contract } = this.read(pipeline, [], outer);
    payload.insert("steps", steps).insert("contract", contract);
    return payload.insert("hooks", outer.hooks).insert("timing", outer.timing);
  }

  private read(pipeline: ClassRef, outer: string[], told: Outer): { steps: StepPlan[]; contract: PipelineContract<ContractPlan> } {
    const where = pipeline.name;
    if (outer.includes(where)) {
      throw new CompileRefusal(where, "the pipeline is nested in itself", "Remove the cycle");
    }
    if (!extendsPipeline(pipeline.node)) {
      throw new CompileRefusal(where, "the class does not extend Pipeline", "Give the name of a class that extends Pipeline");
    }
    if (pipeline.node.members.some((member) => ts.isMethodDeclaration(member) && member.name.getText() === "run")) {
      throw new CompileRefusal(where, "the class has its own run", "Remove it: the compiler writes the run of Pipeline");
    }
    const made = (expression: ts.Expression | undefined, role: string): Made => {
      if (expression === undefined || !ts.isNewExpression(expression) || !ts.isIdentifier(expression.expression)) {
        throw new CompileRefusal(where, `the ${role} is not \`new ClassName(...)\``,
          "Make each step in the constructor of the pipeline, in the call that adds it");
      }
      const ref = findClass(pipeline.source, expression.expression.text, where);
      return { ref, args: expression.arguments ?? [], argSource: pipeline.source };
    };

    const predicateOf = (expression: ts.Expression | undefined): KeyTest | Made =>
      (expression !== undefined && ts.isNewExpression(expression) && ts.isIdentifier(expression.expression)
        && isKeyPredicate(pipeline.source, expression.expression.text)
        ? keyTestOf(expression.arguments ?? [], where) : made(expression, "Predicate"));

    // The label is the class name, with a number from its second use in this pipeline.
    const uses = new Map<string, number>();
    const labelOf = (step: Made): string => {
      const base = step.ref.node.name?.text ?? "default"; // the name that JavaScript gives a default class
      const count = (uses.get(base) ?? 0) + 1;
      uses.set(base, count);
      return count === 1 ? base : `${base}#${count}`;
    };

    const steps: StepPlan[] = [];
    const contract = contractOfProperties(pipeline.node, pipeline.source, where);
    const constructor = pipeline.node.members.find(ts.isConstructorDeclaration);
    for (const statement of constructor?.body?.statements ?? []) {
      const call = ts.isExpressionStatement(statement) && ts.isCallExpression(statement.expression)
        ? statement.expression : undefined;
      if (call !== undefined && call.expression.kind === ts.SyntaxKind.SuperKeyword) continue;
      const set = ts.isExpressionStatement(statement) && ts.isBinaryExpression(statement.expression)
        && statement.expression.operatorToken.kind === ts.SyntaxKind.EqualsToken ? statement.expression : undefined;
      const side = set !== undefined && ts.isPropertyAccessExpression(set.left)
        && set.left.expression.kind === ts.SyntaxKind.ThisKeyword ? set.left.name.text : undefined;
      if (set !== undefined && isSide(side)) {
        contract[side] = conditionsOf(set.right, side, pipeline.source, where);
        continue;
      }
      const method = call !== undefined && ts.isPropertyAccessExpression(call.expression)
        && call.expression.expression.kind === ts.SyntaxKind.ThisKeyword ? call.expression.name.text : undefined;
      if (call === undefined || method === undefined) {
        throw new CompileRefusal(where, `the constructor has a statement that does not add a step (\`${statement.getText().split("\n")[0]}\`)`,
          "Keep only super() and the calls that add steps");
      }
      if (method === "addFilter") {
        const filter = made(call.arguments[0], "Filter");
        steps.push({ kind: "filter", label: labelOf(filter), filter });
      } else if (method === "addValve") {
        const predicate = predicateOf(call.arguments[0]);
        const filter = made(call.arguments[1], "Filter");
        steps.push({ kind: "valve", label: labelOf(filter), predicate, filter });
      } else if (method === "addTap") {
        const tap = made(call.arguments[0], "Tap");
        steps.push({ kind: "tap", label: labelOf(tap), tap });
      } else if (method === "addPipeline") {
        const inner = made(call.arguments[0], "nested pipeline");
        if (inner.args.length > 0) {
          throw new CompileRefusal(where, `the nested pipeline \`${inner.ref.name}\` takes arguments`,
            "Give the nested pipeline no arguments");
        }
        steps.push({ kind: "pipeline", label: labelOf(inner), ...this.read(inner.ref, [...outer, where], told) });
      } else if (method === "useHook") {
        if (outer.length > 0) {
          throw new CompileRefusal(where, "the nested pipeline has a Hook", "Add the Hook to the outer pipeline");
        }
        const hook = call.arguments[0];
        if (hook === undefined || !ts.isNewExpression(hook) || !ts.isIdentifier(hook.expression)) {
          throw new CompileRefusal(where, "the Hook is not `new ClassName(...)`", "Make the Hook in the call that adds it, so that it has a name");
        }
        told.hooks.push(hook.expression.text);
      } else if (method === "observe") {
        const options = observeOptions(call.arguments[0], where);
        if (options.lineage) {
          throw new CompileRefusal(where, "the pipeline turns on lineage",
            "There is no Payload to label. Turn lineage off, or run the pipeline itself");
        }
        // The timings of a nested pipeline are in its own State, which nobody sees.
        if (outer.length === 0) told.timing = options.timing;
      } else {
        throw new CompileRefusal(where, `the constructor calls \`this.${method}\``,
          "Keep only super() and the calls that add steps");
      }
    }
    return { steps, contract: { owner: pipeline.node.name?.text ?? "default", contract } };
  }
}
