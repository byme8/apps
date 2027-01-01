import type { ToolPatch } from "../../../protocol";
import { fieldsOf } from "../tools/looks";
import type { Access } from "./types";

type Entry = NonNullable<NonNullable<Access["fileSystem"]>["entries"]>[number];

function placeOf({ path }: Entry): string {
  switch (path.type) {
    case "path":
      return path.path;
    case "glob_pattern":
      return path.pattern;
    case "special": {
      const name = `the ${path.value.kind.replaceAll("_", " ")}`;

      return path.value.subpath ? `${name}: ${path.value.subpath}` : name;
    }
  }
}

export function accessFields({ network, fileSystem }: Access): Record<string, unknown> {
  const fields: Record<string, unknown> = network?.enabled ? { network: true } : {};
  const { read, write, entries } = fileSystem ?? {};

  if (!entries?.length) {
    return { ...fields, ...(read?.length ? { read } : {}), ...(write?.length ? { write } : {}) };
  }

  for (const kind of new Set(entries.map(({ access }) => access))) {
    fields[kind] = entries.filter(({ access }) => access === kind).map(placeOf);
  }

  return fields;
}

export function accessLook(access: Access): Pick<ToolPatch, "title" | "kind" | "input"> {
  return { title: "Get more access", kind: "other", input: fieldsOf(accessFields(access)) };
}
