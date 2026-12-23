// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import type { Filter, Payload } from "codeupipe";
import ts from "typescript";

import type { Finding } from "./finding.ts";
import { primitiveKind } from "./primitive-kind.ts";
import type { PrimitiveKind } from "./primitive-kind.ts";
import { CONTRACT_NOT_CHECKED, makeFinding } from "./rules.ts";
import type { Source } from "./source.ts";

const SIDES = ["requires", "ensures"];

/** The number of letters to add, remove or change to make `a` into `b`. */
function distance(a: string, b: string): number {
  let row = Array.from({ length: b.length + 1 }, (_, index) => index);
  [...a].forEach((letter, i) => {
    const next = [i + 1];
    [...b].forEach((other, j) => {
      next.push(Math.min((next[j] ?? 0) + 1, (row[j + 1] ?? 0) + 1, (row[j] ?? 0) + Number(letter !== other)));
    });
    row = next;
  });
  return row[b.length] ?? 0;
}

/** The side that `name` nearly is, such as `requires` for `require`, `_requires` and `requirements`. */
function nearSide(name: string): string | undefined {
  const plain = name.replace(/^[#_]+|_+$/g, "").toLowerCase();
  return SIDES.find((side) => plain.startsWith(side.slice(0, -2)) || distance(plain, side) <= 2);
}

/** What the names at the top of a file are: the value of each `const`, and the names that are imported. */
type Names = { values: Map<string, ts.Expression>; imported: Set<string> };

function namesOf(tree: ts.SourceFile): Names {
  const names: Names = { values: new Map(), imported: new Set() };
  for (const statement of tree.statements) {
    if (ts.isVariableStatement(statement)) {
      for (const { name, initializer } of statement.declarationList.declarations) {
        if (ts.isIdentifier(name) && initializer !== undefined) names.values.set(name.text, initializer);
      }
    } else if (ts.isImportDeclaration(statement)) {
      const named = statement.importClause?.namedBindings;
      if (named !== undefined && ts.isNamedImports(named)) named.elements.forEach((each) => names.imported.add(each.name.text));
      if (statement.importClause?.name !== undefined) names.imported.add(statement.importClause.name.text);
    }
  }
  return names;
}

/** Does this value make a Predicate, itself or through a name of this file? */
function hasPredicate(value: ts.Node, names: Names, seen: string[] = []): boolean {
  if (ts.isNewExpression(value)) {
    const made = ts.isPropertyAccessExpression(value.expression) ? value.expression.name.text : value.expression.getText();
    if (made.endsWith("Predicate")) return true;
  }
  if (ts.isIdentifier(value) && !seen.includes(value.text)) {
    const known = names.values.get(value.text);
    if (known !== undefined && hasPredicate(known, names, [...seen, value.text])) return true;
  }
  return ts.forEachChild(value, (child) => hasPredicate(child, names, seen)) ?? false;
}

/** A property that is set: `name = value` in a class, or `x.name = value`. */
type Property = { node: ts.Node; name: string; value: ts.Expression; kind: PrimitiveKind | undefined; isStatic: boolean };

function propertiesOf(tree: ts.SourceFile): Property[] {
  const found: Property[] = [];
  const visit = (node: ts.Node, owner: PrimitiveKind | undefined): void => {
    if (ts.isPropertyDeclaration(node) && node.initializer !== undefined && !ts.isComputedPropertyName(node.name)) {
      const isStatic = ts.getModifiers(node)?.some((each) => each.kind === ts.SyntaxKind.StaticKeyword) ?? false;
      found.push({ node: node.name, name: node.name.text, value: node.initializer, kind: owner, isStatic });
    } else if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.EqualsToken && ts.isPropertyAccessExpression(node.left)) {
      const kind = node.left.expression.kind === ts.SyntaxKind.ThisKeyword ? owner : undefined;
      found.push({ node: node.left, name: node.left.name.text, value: node.right, kind, isStatic: false });
    }
    const inside = ts.isClassLike(node) ? primitiveKind(node) : owner;
    ts.forEachChild(node, (child) => visit(child, inside));
  };
  visit(tree, undefined);
  return found;
}

/**
 * CUP-I010: a step contract that no run checks.
 *
 * The Pipeline reads `requires` and `ensures` from a step. A step with
 * `require` works, with no check and no message. Flagged:
 *
 * - a property with a name that is nearly `requires` or `ensures`, when its
 *   value has a Predicate: `require = [new KeyPredicate("n")]`;
 * - `require` or `ensure` on a Filter, a Tap or a Pipeline, when its value is
 *   a name that the file imports, which this linter does not follow;
 * - `requires` or `ensures` on a Predicate or a Hook, which have none, and one
 *   that is `static`, which the Pipeline does not read.
 *
 * A setting such as `required = ["name", "email"]` is not flagged: its value
 * has no Predicate.
 *
 * Input keys: `sources`, `findings`.
 * Output keys: `findings`, with CUP-I010 findings appended.
 */
export class AnalyzeContractNamesFilter implements Filter {
  call(payload: Payload): Payload {
    const findings = [...(payload.get<Finding[]>("findings") ?? [])];
    for (const source of payload.get<Source[]>("sources") ?? []) {
      const names = namesOf(source.tree);
      for (const property of propertiesOf(source.tree)) {
        const what = this.problem(property, names);
        if (what !== undefined) findings.push(makeFinding(source, property.node, CONTRACT_NOT_CHECKED, what));
      }
    }
    return payload.insert("findings", findings);
  }

  /** What is wrong with this property, or undefined. */
  private problem({ name, value, kind, isStatic }: Property, names: Names): string | undefined {
    const shown = hasPredicate(value, names);
    if (SIDES.includes(name)) {
      if (shown && (kind === "Predicate" || kind === "Hook")) return `A ${kind} has no step contract, so \`${name}\` is never checked`;
      if (shown && isStatic) return `\`static ${name}\` is not read, so this step contract is never checked. Remove \`static\``;
      return undefined;
    }
    const near = nearSide(name);
    if (near === undefined) return undefined;
    const fromElsewhere = ts.isIdentifier(value) && names.imported.has(value.text) && (name === "require" || name === "ensure")
      && (kind === "Filter" || kind === "Tap" || kind === "Pipeline");
    return shown || fromElsewhere
      ? `\`${name}\` is not read, so this step contract is never checked. The name is \`${near}\`` : undefined;
  }
}
