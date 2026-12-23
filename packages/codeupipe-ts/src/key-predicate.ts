// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
/** The types of a Payload (conformance/API.md, "Payload"). */
export type KeyType = "null" | "bool" | "number" | "string" | "list" | "map";

const TYPES: readonly string[] = ["null", "bool", "number", "string", "list", "map"];

/** What a KeyPredicate reads. A Payload has both. */
type Keyed = { has(key: string): boolean; get(key: string): unknown };

/**
 * KeyPredicate: true when the Payload has `key` and its value has the type
 * `type`. With no `type` the key is only there, also with a null value.
 *
 * The one Predicate that the library has. A tool can read which key it is
 * about, which it cannot do for a Predicate of your own.
 */
export class KeyPredicate {
  readonly key: string;
  readonly type: KeyType | undefined;

  constructor(key: string, type?: KeyType) {
    if (type !== undefined && !TYPES.includes(type)) {
      throw new TypeError(`KeyPredicate has no type ${String(type)}. The types are: ${TYPES.join(", ")}.`);
    }
    this.key = key;
    this.type = type;
  }

  test(payload: Keyed): boolean {
    if (!payload.has(this.key)) return false;
    const value = payload.get(this.key);
    switch (this.type) {
      case undefined: return true;
      case "null": return value === null;
      case "bool": return typeof value === "boolean";
      case "list": return Array.isArray(value);
      case "map": return typeof value === "object" && value !== null && !Array.isArray(value);
      default: return typeof value === this.type;
    }
  }

  toString(): string {
    return this.type === undefined ? `KeyPredicate(${this.key})` : `KeyPredicate(${this.key}, ${this.type})`;
  }
}
