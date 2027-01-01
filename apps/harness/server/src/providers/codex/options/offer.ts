import type { SessionOption } from "../../../protocol";
import type { Link } from "../link/link";
import { configRead } from "../link/types";
import { greet } from "../session/beginning";
import { askSilently } from "../silent";
import { readModels, usualOf } from "./models";
import { OWN_SETTINGS } from "./modes";
import { Options } from "./options";
import { readRequirements } from "./requirements";

function withoutOwnSettings(option: SessionOption): SessionOption {
  if (!("groups" in option)) {
    return option;
  }

  const groups = option.groups.map((group) => {
    return { ...group, values: group.values.filter(({ value }) => value !== OWN_SETTINGS) };
  });

  return { ...option, groups };
}

async function read(link: Link): Promise<SessionOption[]> {
  await greet(link);

  const models = await readModels(link);
  const { config } = await link.request("config/read", {}, configRead);
  const { model, defaultReasoningEffort } = usualOf(models, config.model);

  const requirements = await readRequirements(link);
  const opened = { thread: { id: "" }, model, reasoningEffort: defaultReasoningEffort };

  return new Options(models, opened, requirements).list().map(withoutOwnSettings);
}

export function readOffer(cli: string, signal: AbortSignal): Promise<SessionOption[]> {
  return askSilently({ cli, signal }, read);
}
