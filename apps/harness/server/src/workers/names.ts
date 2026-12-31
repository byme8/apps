export const FUNCTIONS = [
  "step",
  "progress",
  "log",
  "sh",
  "read",
  "write",
  "list",
  "find",
  "replace",
  "remove",
  "path",
  "dir",
  "console",
  "process",
];

const LANGUAGE = new Set(
  [
    "undefined NaN Infinity isNaN isFinite parseInt parseFloat",
    "encodeURI encodeURIComponent decodeURI decodeURIComponent escape unescape",
    "Object Array String Number Boolean Symbol BigInt Math JSON Date RegExp Intl Temporal",
    "Map Set WeakMap WeakSet WeakRef FinalizationRegistry Iterator Promise Proxy Reflect",
    "Error AggregateError EvalError RangeError ReferenceError SyntaxError TypeError URIError",
    "SuppressedError DisposableStack AsyncDisposableStack DOMException",
    "ArrayBuffer SharedArrayBuffer Atomics DataView Int8Array Uint8Array Uint8ClampedArray",
    "Int16Array Uint16Array Int32Array Uint32Array Float16Array Float32Array Float64Array",
    "BigInt64Array BigUint64Array",
    "URL URLSearchParams URLPattern TextEncoder TextDecoder Buffer atob btoa",
    "setTimeout clearTimeout setInterval clearInterval setImmediate clearImmediate",
    "queueMicrotask structuredClone performance crypto AbortController AbortSignal",
  ].flatMap((line) => line.split(" ")),
);

const MODULE_NAMES = ["require", "module", "exports", "__filename", "__dirname"];

export function closedNames(): string[] {
  const all = new Set([...Object.getOwnPropertyNames(globalThis), ...MODULE_NAMES]);

  return [...all].filter(
    (name) =>
      /^[A-Za-z_$][\w$]*$/.test(name) &&
      name !== "eval" &&
      !LANGUAGE.has(name) &&
      !FUNCTIONS.includes(name),
  );
}
