// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
import { basename, dirname, relative, sep } from "node:path";

import type { Filter, Payload } from "codeupipe";
import ts from "typescript";

import { CompileRefusal } from "./compile-refusal.ts";
import { observedCode } from "./observed-code.ts";
import { realPath } from "./real-path.ts";
import { importsOf, isCoreImport } from "./source-files.ts";
import type { ImportBinding } from "./source-files.ts";
import { CONTRACT_ERROR, checkLines } from "./step-contract.ts";
import type { LoweredContract, LoweredFunction, LoweredStep, PipelineContract } from "./step-plan.ts";

const HELPERS: Record<string, string> = {
  cup_get: `function cup_get<T = unknown>(data: Map<string, unknown>, key: string): T | null;
function cup_get<T>(data: Map<string, unknown>, key: string, fallback: T): T;
function cup_get(data: Map<string, unknown>, key: string, fallback: unknown = null): unknown {
  return data.has(key) ? data.get(key) : fallback;
}`,
  cup_remove: `function cup_remove(data: Map<string, unknown>, key: string): Map<string, unknown> {
  data.delete(key);
  return data;
}`,
  cup_merge: `function cup_merge(data: Map<string, unknown>, other: Record<string, unknown>): Map<string, unknown> {
  for (const [key, value] of Object.entries(other)) data.set(key, value);
  return data;
}`,
};

/** The names that the module exports. A step cannot import something with one of them. */
const EXPORTED = new Set(["run", "runObserved", "newState", "RunState", "RunHook", "RunOptions", "SOURCE_HOOKS"]);

/** The functions of a step contract. */
function functionsOfContract({ requires, ensures }: LoweredContract): LoweredFunction[] {
  return [...requires, ...ensures].flatMap(({ code }) => (code === undefined ? [] : [code]));
}

/** The functions of the steps, with those of each nested pipeline in place. */
function functionsOf(steps: LoweredStep[]): LoweredFunction[] {
  return steps.flatMap((step) => {
    if (step.kind === "pipeline") return [...functionsOfContract(step.contract.contract), ...functionsOf(step.steps)];
    const own = step.kind === "filter" ? [step.filter] : step.kind === "tap" ? [step.tap] : [step.predicate, step.filter];
    return [...own, ...functionsOfContract(step.contract)];
  });
}

/** Whether a step or a nested pipeline has a step contract. */
function hasContract(steps: LoweredStep[]): boolean {
  return steps.some((step) => {
    const { requires, ensures } = step.kind === "pipeline" ? step.contract.contract : step.contract;
    return requires.length + ensures.length > 0 || (step.kind === "pipeline" && hasContract(step.steps));
  });
}

/** The names that a file declares at its top level, without its imports. */
function topLevelNames(tree: ts.SourceFile): Set<string> {
  const names = new Set<string>();
  for (const statement of tree.statements) {
    if (ts.isVariableStatement(statement)) {
      for (const declaration of statement.declarationList.declarations) names.add(declaration.name.getText());
    } else if ((ts.isFunctionDeclaration(statement) || ts.isClassDeclaration(statement) || ts.isInterfaceDeclaration(statement)
      || ts.isTypeAliasDeclaration(statement) || ts.isEnumDeclaration(statement)) && statement.name !== undefined) {
      names.add(statement.name.text);
    }
  }
  return names;
}

/**
 * Writes the module: the imports that the steps need, the helpers, one
 * function for each step, `run`, and `runObserved` (the same run, with State
 * and Hooks). A pipeline with a Hook has no `run`, so that the Hook is not
 * lost unseen.
 *
 * Input keys: `lowered`, `contract`, `hooks`, `timing`, `file`, `className`, optional
 * `outFile` (the place of the module, so that its imports are relative to it).
 * Output keys: `code`.
 */
export class EmitModuleFilter implements Filter {
  call(payload: Payload): Payload {
    const lowered = payload.get<LoweredStep[]>("lowered") ?? [];
    const outFile = payload.get<string>("outFile") ?? undefined;
    const own = payload.get<PipelineContract<LoweredContract>>("contract") ?? { owner: "", contract: { requires: [], ensures: [] } };
    const functions = [...functionsOfContract(own.contract), ...functionsOf(lowered)];
    const checks = own.contract.requires.length + own.contract.ensures.length > 0 || hasContract(lowered);

    const imports = new Map<string, ImportBinding>();
    const helpers = new Set<string>();
    for (const lower of functions) {
      if (lower.source === undefined) continue; // a KeyPredicate uses nothing
      const bindings = importsOf(lower.source);
      const declared = topLevelNames(lower.source.tree);
      for (const name of lower.names) {
        if (HELPERS[name] !== undefined) {
          helpers.add(name);
          continue;
        }
        const binding = bindings.find((candidate) => candidate.local === name);
        if (binding !== undefined) {
          if (isCoreImport(binding)) {
            throw new CompileRefusal(lower.name, `the step uses \`${name}\` from codeupipe`,
              "Compiled code has no import of codeupipe. Use only the operations of the Payload");
          }
          if (EXPORTED.has(name) || (checks && name === "StepContractError")) {
            throw new CompileRefusal(lower.name, `the step imports \`${name}\`, and the compiled module exports that name`,
              "Give the import another name");
          }
          const other = imports.get(name);
          if (other !== undefined && (other.imported !== binding.imported || (other.file ?? other.specifier) !== (binding.file ?? binding.specifier))) {
            throw new CompileRefusal(lower.name, `two steps import different things with the name \`${name}\``,
              "Give one of the imports another name");
          }
          imports.set(name, binding);
        } else if (declared.has(name)) {
          throw new CompileRefusal(lower.name, `the step uses \`${name}\`, which its file declares beside the class`,
            `Move \`${name}\` to its own file and import it`);
        }
      }
    }

    const specifierOf = (binding: ImportBinding): string => {
      if (binding.file === undefined) return binding.specifier;
      if (outFile === undefined) return binding.file;
      const path = relative(dirname(outFile), realPath(binding.file)).split(sep).join("/");
      return path.startsWith(".") ? path : "./" + path;
    };
    const importLines = [...imports.values()].sort((a, b) => (a.local < b.local ? -1 : 1)).map((binding) => {
      const type = binding.typeOnly ? "type " : "";
      const what = binding.imported === "default" ? binding.local
        : binding.imported === "*" ? `* as ${binding.local}`
        : binding.imported === binding.local ? `{ ${binding.local} }` : `{ ${binding.imported} as ${binding.local} }`;
      return `import ${type}${what} from ${JSON.stringify(specifierOf(binding))};`;
    });

    const invoke = (lower: LoweredFunction) => `${lower.isAsync ? "await " : ""}${lower.name}(data)`;
    const linesOf = (steps: LoweredStep[]): string[] => steps.flatMap((step) => {
      if (step.kind === "pipeline") {
        const { owner, contract } = step.contract;
        return [...checkLines(contract.requires, owner, "requires", "  "), ...linesOf(step.steps),
          ...checkLines(contract.ensures, owner, "ensures", "  ")];
      }
      const pad = step.kind === "filter" ? "  " : "    ";
      const requires = checkLines(step.contract.requires, step.label, "requires", pad);
      const ensures = checkLines(step.contract.ensures, step.label, "ensures", pad);
      const plain = requires.length + ensures.length === 0;
      if (step.kind === "filter") return [...requires, `  ${invoke(step.filter)};`, ...ensures];
      if (step.kind === "valve") {
        const when = `  if (${step.predicate.name}(data))`;
        return plain ? [`${when} ${invoke(step.filter)};`]
          : [`${when} {`, ...requires, `    ${invoke(step.filter)};`, ...ensures, "  }"];
      }
      // A Tap failure never stops the run.
      const ignore = "} catch { /* a Tap failure does not stop the run */ }";
      return plain ? [`  try { ${invoke(step.tap)}; ${ignore}`] : ["  try {", ...requires, `    ${invoke(step.tap)};`, `  ${ignore}`];
    });

    const runLines = [...checkLines(own.contract.requires, own.owner, "requires", "  "), ...linesOf(lowered),
      ...checkLines(own.contract.ensures, own.owner, "ensures", "  ")];
    const hooks = payload.get<string[]>("hooks") ?? [];

    const file = payload.get<string>("file") ?? "";
    const parts = [
      `// Made by codeupipe-compile from ${basename(file)}:${payload.get<string>("className")}. Do not edit.\n`
      + "// This file has no import of codeupipe. It gives the same output as the pipeline.",
      ...(importLines.length > 0 ? [importLines.join("\n")] : []),
      ...(checks ? [CONTRACT_ERROR] : []),
      ...[...helpers].sort().map((name) => HELPERS[name] ?? ""),
      ...functions.map((lower) => [...lower.consts, lower.code].join("\n")),
      ...(hooks.length > 0 ? [] : ["/** Runs the steps in order on a copy of `input`, and returns the result. */\n"
      + "export async function run(input: Record<string, unknown>): Promise<Record<string, unknown>> {\n"
      + "  const data = new Map<string, unknown>(Object.entries(input));\n"
      + (runLines.length > 0 ? runLines.join("\n") + "\n" : "")
      + "  return Object.fromEntries(data);\n}"]),
      observedCode(lowered, linesOf, hooks, payload.get<boolean>("timing") ?? false, own),
    ];
    return payload.insert("code", parts.join("\n\n") + "\n");
  }
}
