// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The KeyPredicate of a valve: what `new KeyPredicate(key, type)` asks, as an expression on the Map `data`.
import ts from "typescript";

import { CompileRefusal } from "./compile-refusal.ts";
import { literalText } from "./literal.ts";
import { importsOf, isCoreImport } from "./source-files.ts";
import type { Source } from "./source-files.ts";
import type { KeyTest } from "./step-plan.ts";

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
