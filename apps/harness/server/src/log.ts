const FRAMES_SHOWN = 8;

export function log(message: string): void {
  process.stderr.write(`${message}\n`);
}

function framesOf(error: Error): string[] {
  const lines = (error.stack ?? "").split("\n");

  return lines.filter((line) => /^\s+at /.test(line)).slice(0, FRAMES_SHOWN);
}

function nameOf(error: Error): string {
  const hasCode = "code" in error && typeof error.code === "string";

  return hasCode ? `${error.name} ${error.code}` : error.name;
}

export function logError(where: string, error: unknown): void {
  if (error instanceof Error) {
    log([`${where}: ${nameOf(error)}`, ...framesOf(error)].join("\n"));
  } else {
    log(`${where}: ${typeof error}`);
  }
}
