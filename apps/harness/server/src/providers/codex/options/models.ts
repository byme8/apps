import { RequestError } from "../../../protocol";
import type { Link } from "../link/link";
import { type Model, modelPage } from "../link/types";

const NO_MODELS = "Codex told no models.";

export function usualOf(models: Model[], configured?: string | null): Model {
  const usual =
    models.find(({ model }) => model === configured) ??
    models.find(({ isDefault }) => isDefault) ??
    models[0];

  if (!usual) {
    throw new RequestError("agent", NO_MODELS);
  }

  return usual;
}

export async function readModels(link: Link): Promise<Model[]> {
  const models: Model[] = [];
  let cursor: string | null | undefined;

  do {
    const page = await link.request("model/list", { cursor }, modelPage);

    models.push(...page.data);
    cursor = page.nextCursor;
  } while (cursor);

  return models;
}
