import type { CompareRequest, GroupRequest, GroupReport, Report, WasmBindings } from "./contract.js";
export type * from "./contract.js";

const MAX_INPUT_BYTES = 32 * 1024 * 1024;
function encode(request: CompareRequest | GroupRequest): string {
  const input = JSON.stringify(request);
  if (input.length > MAX_INPUT_BYTES || new TextEncoder().encode(input).byteLength > MAX_INPUT_BYTES) {
    throw new Error("input exceeds 32 MiB");
  }
  return input;
}

/** Inject already initialized bindings, in either Node or a browser Worker. */
export function createKernel(wasm: WasmBindings) {
  return {
    version: wasm.kernel_version(),
    compare(request: CompareRequest): Report {
      return JSON.parse(wasm.compare_json(encode(request))) as Report;
    },
    group(request: GroupRequest): GroupReport {
      return JSON.parse(wasm.group_json(encode(request))) as GroupReport;
    }
  };
}
