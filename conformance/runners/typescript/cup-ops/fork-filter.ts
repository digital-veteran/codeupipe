// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import type { Filter, Payload } from "../../../../packages/codeupipe-ts/src/index.ts";

/** a copy, with key = value inserted, kept at `to` as a map */
export class ForkFilter implements Filter {
  readonly key: string;
  readonly value: unknown;
  readonly to: string;

  constructor(key: string, value: unknown, to: string) {
    this.key = key;
    this.value = value;
    this.to = to;
  }

  call(payload: Payload): Payload {
    const forked = payload.copy();
    forked.insert(this.key, this.value);
    return payload.insert(this.to, forked.toDict());
  }
}
