import type { Heard, OptionValue, SessionOption, TurnEnd } from "../../../protocol";
import type { Ending } from "../script/step";

function nameOf({ groups }: SessionOption, value: OptionValue): string {
  if (typeof value === "boolean") {
    return value ? "On" : "Off";
  }

  const named = groups.flatMap(({ values }) => values).find((known) => known.value === value);

  return named?.name ?? value;
}

export function heardOption(
  options: SessionOption[],
  id: string,
  value: OptionValue,
): Heard | undefined {
  const option = options.find((known) => known.id === id);

  return option && { kind: "option", name: option.name, value: nameOf(option, value) };
}

function howFailed({ kind, sessionEnded }: { kind: string; sessionEnded: boolean }): TurnEnd {
  if (sessionEnded) {
    return "crashed";
  }

  return kind === "signIn" ? "signIn" : "failed";
}

export function heardEnding(ending: Ending): Heard {
  const how = ending.event === "turnEnded" ? ending.data.reason : howFailed(ending.data);

  return { kind: "ended", how };
}
