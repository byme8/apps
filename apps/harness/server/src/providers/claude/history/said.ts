export type Said =
  { kind: "message"; text: string } | { kind: "output"; text: string } | { kind: "interrupted" };

const INTERRUPTED = /^\[Request interrupted by user[^\]]*\]$/;
const NOT_SAID = /<(system-reminder|local-command-caveat|task-notification)>[\s\S]*?<\/\1>/g;
const OUTPUT = /^<local-command-(stdout|stderr)>([\s\S]*)<\/local-command-\1>$/;
const NAME = /<command-name>\/?([\s\S]*?)<\/command-name>/;
const ARGUMENTS = /<command-args>([\s\S]*?)<\/command-args>/;
const COMMAND_START = /^<command-(?:name|message)>/;

function commandIn(text: string): string | undefined {
  const name = COMMAND_START.test(text) ? NAME.exec(text)?.[1]?.trim() : undefined;
  const given = ARGUMENTS.exec(text)?.[1]?.trim();

  return name ? `/${name} ${given ?? ""}`.trimEnd() : undefined;
}

export function saidIn(written: string): Said | undefined {
  const text = written.trim();

  if (text.replace(NOT_SAID, "").trim() === "") {
    return undefined;
  }

  if (INTERRUPTED.test(text)) {
    return { kind: "interrupted" };
  }

  const output = OUTPUT.exec(text)?.[2];

  if (output !== undefined) {
    return output.trim() ? { kind: "output", text: output } : undefined;
  }

  return { kind: "message", text: commandIn(text) ?? written };
}
