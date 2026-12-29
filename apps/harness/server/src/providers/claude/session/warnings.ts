const EXPECTED = "CLAUDE_SDK_CAN_USE_TOOL_SHADOWED";

type Emit = (warning: string | Error, ...rest: unknown[]) => void;

function codeOf([first, second]: unknown[]): unknown {
  return typeof first === "object" && first !== null && "code" in first ? first.code : second;
}

export function hideExpectedWarning(): void {
  const emit = process.emitWarning.bind(process) as Emit;

  process.emitWarning = ((warning, ...rest) => {
    if (codeOf(rest) !== EXPECTED) {
      emit(warning, ...rest);
    }
  }) as Emit as typeof process.emitWarning;
}
