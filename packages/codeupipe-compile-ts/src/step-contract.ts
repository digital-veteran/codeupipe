// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import ts from "typescript";

import { CompileRefusal } from "./compile-refusal.ts";
import { isLiteral, literalText } from "./literal.ts";
import { findClass, importsOf, isCoreImport } from "./source-files.ts";
import type { Source } from "./source-files.ts";
import type { ConditionPlan, ContractPlan, KeyTest, LoweredCondition } from "./step-plan.ts";

export type Side = "requires" | "ensures";

/** Gives the literal that a name or a `this.name` stands for in a constructor, or undefined. */
export type Resolve = (expression: ts.Expression) => ts.Expression | undefined;

const none: Resolve = () => undefined;

export function isSide(name: string | undefined): name is Side {
  return name === "requires" || name === "ensures";
}

function unwrap(node: ts.Expression): ts.Expression {
  return ts.isParenthesizedExpression(node) || ts.isAsExpression(node) || ts.isSatisfiesExpression(node)
    ? unwrap(node.expression) : node;
}

const TYPES = new Map<string, (value: string) => string>([
  ["null", (value) => `${value} === null`],
  ["bool", (value) => `typeof ${value} === "boolean"`],
  ["number", (value) => `typeof ${value} === "number"`],
  ["string", (value) => `typeof ${value} === "string"`],
  ["list", (value) => `Array.isArray(${value})`],
  ["map", (value) => `typeof ${value} === "object" && ${value} !== null && !Array.isArray(${value})`],
]);

/** Whether `name` in this file is the KeyPredicate of codeupipe, and not a class of the project. */
export function isKeyPredicate(source: Source, name: string): boolean {
  const binding = importsOf(source).find((candidate) => candidate.local === name);
  return binding !== undefined && binding.imported === "KeyPredicate" && isCoreImport(binding);
}

/** The key and the type of `new KeyPredicate(key, type)`, from its literal arguments. */
export function keyTestOf(args: readonly ts.Expression[], where: string): KeyTest { // cup: allow-plain a part of the compiler: it reads one expression
  const [key, type] = args.map(unwrap);
  const isText = (node: ts.Expression | undefined): node is ts.StringLiteralLike => node !== undefined && ts.isStringLiteralLike(node);
  if (!isText(key) || args.length > 2) {
    throw new CompileRefusal(where, "the key of a KeyPredicate is not literal text", 'Write new KeyPredicate("key", "number")');
  }
  if (type === undefined || literalText(type) === "undefined") return { key: key.text, type: undefined };
  if (!isText(type) || !TYPES.has(type.text)) {
    throw new CompileRefusal(where, `KeyPredicate has no type \`${type.getText()}\``, `The types are: ${[...TYPES.keys()].join(", ")}`);
  }
  return { key: key.text, type: type.text };
}

/** The test of a KeyPredicate as an expression on the Map `data`. */
export function keyExpression({ key, type }: KeyTest): string {
  const typed = type === undefined ? undefined : TYPES.get(type);
  return typed === undefined ? `data.has(${JSON.stringify(key)})` : typed(`data.get(${JSON.stringify(key)})`);
}

/** The conditions of one side, from the list that the class gives: `[new KeyPredicate("n"), new OwnPredicate(1)]`. */
export function conditionsOf( // cup: allow-plain a part of the compiler: it reads one expression
  given: ts.Expression | undefined, side: Side, source: Source, where: string, resolve: Resolve = none): ConditionPlan[] {
  const list = given === undefined ? undefined : unwrap(given);
  if (list === undefined || (ts.isIdentifier(list) && list.text === "undefined")) return [];
  if (!ts.isArrayLiteralExpression(list)) {
    throw new CompileRefusal(where, `${side} is not a list that is written there (\`${list.getText()}\`)`,
      `Write it in the class: ${side} = [new KeyPredicate("key", "number")]`);
  }
  const uses = new Map<string, number>();
  return list.elements.map((element) => {
    const made = unwrap(element);
    if (!ts.isNewExpression(made) || !ts.isIdentifier(made.expression)) {
      throw new CompileRefusal(where, `a condition of ${side} is not \`new ClassName(...)\` (\`${element.getText()}\`)`,
        "Make each condition in the list");
    }
    const args = (made.arguments ?? []).map((argument) => {
      const value = isLiteral(argument) ? argument : resolve(argument);
      if (value === undefined) {
        throw new CompileRefusal(where, `a condition of ${side} has an argument that is not a literal (\`${argument.getText()}\`)`,
          "Give it a literal, or a parameter of the constructor of the step");
      }
      return value;
    });
    const name = made.expression.text;
    if (isKeyPredicate(source, name)) {
      const key = keyTestOf(args, where);
      return { name: key.type === undefined ? `KeyPredicate(${key.key})` : `KeyPredicate(${key.key}, ${key.type})`, test: key };
    }
    const ref = findClass(source, name, where);
    const base = ref.node.name?.text ?? "default";
    const count = (uses.get(base) ?? 0) + 1;
    uses.set(base, count);
    return { name: count === 1 ? base : `${base}#${count}`, test: { ref, args, argSource: source } };
  });
}

/**
 * The step contract that the properties of a class give. A static property
 * is not one: a run does not read it. A getter or a method is refused.
 */
export function contractOfProperties(node: ts.ClassDeclaration, source: Source, where: string): ContractPlan { // cup: allow-plain a part of the compiler: it reads one class
  const contract: ContractPlan = { requires: [], ensures: [] };
  for (const member of node.members) {
    const name = member.name === undefined ? undefined
      : ts.isIdentifier(member.name) || ts.isStringLiteral(member.name) ? member.name.text : undefined;
    if (!isSide(name) || (ts.canHaveModifiers(member) && ts.getModifiers(member)?.some((each) => each.kind === ts.SyntaxKind.StaticKeyword))) continue;
    if (!ts.isPropertyDeclaration(member)) {
      throw new CompileRefusal(where, `${name} is not a property`, `Write ${name} = [...]`);
    }
    contract[name] = conditionsOf(member.initializer, name, source, where);
  }
  return contract;
}

/** The lines that check one side. They throw, as the Pipeline does. */
export function checkLines(conditions: LoweredCondition[], label: string, side: Side, pad: string): string[] {
  return conditions.map(({ name, test }) =>
    `${pad}if (!(${test})) throw new StepContractError(${JSON.stringify(label)}, "${side}", ${JSON.stringify(name)});`);
}

/** The error, for a module that has a check. It has the shape of the one of codeupipe. */
export const CONTRACT_ERROR = `/** A step was given data that it does not accept, or broke its promise. */
export class StepContractError extends Error {
  readonly step: string;
  readonly side: "requires" | "ensures";
  readonly condition: string;

  constructor(step: string, side: "requires" | "ensures", condition: string) {
    super(\`\${step} \${side} \${condition}\`);
    this.name = "StepContractError";
    this.step = step;
    this.side = side;
    this.condition = condition;
  }
}`;
