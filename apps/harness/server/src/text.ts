const HIGH_SURROGATE = /[\uD800-\uDBFF]$/;
const LOW_SURROGATE = /^[\uDC00-\uDFFF]/;

export function startOf(value: string, length: number): string {
  const start = value.slice(0, length);

  return value.length > length ? start.replace(HIGH_SURROGATE, "") : start;
}

export function endOf(value: string, length: number): string {
  const end = value.slice(-length);

  return value.length > length ? end.replace(LOW_SURROGATE, "") : end;
}

export function wellFormed<Value>(value: Value): Value {
  const source = JSON.stringify(value, (_key, part: unknown) => {
    return typeof part === "string" ? part.toWellFormed() : part;
  });

  return JSON.parse(source) as Value;
}

export function capitalised(word: string): string {
  return word.charAt(0).toUpperCase() + word.slice(1);
}
