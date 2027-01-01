import type { Link } from "../link/link";
import { type Requirements, requirementsRead } from "../link/types";

export async function readRequirements(link: Link): Promise<Requirements> {
  const { requirements } = await link.request("configRequirements/read", {}, requirementsRead);

  return requirements;
}
