import { z } from "zod";

import type { Place } from "../../protocol";
import { place, whole } from "./inputs";
import { type Call, readOnly } from "./shared";
import { ABOUT_CREATE_GROUP, ABOUT_EDIT_GROUP, ABOUT_ORGANISE, INPUTS } from "./texts";

export const ORGANISE = "organise_threads";
export const CREATE_GROUP = "create_group";
export const EDIT_GROUP = "edit_group";

export function organiseTools(called: Call) {
  const organise = readOnly({
    name: ORGANISE,
    about: ABOUT_ORGANISE,
    input: {
      threads: z.array(z.number().int().min(0)).min(1).describe(INPUTS.threads),
      place: place(),
    },
    call: ({ threads, place }) =>
      called({ kind: "organiseThreads", threads, place: place as Place }),
  });

  const createGroup = readOnly({
    name: CREATE_GROUP,
    about: ABOUT_CREATE_GROUP,
    input: { name: z.string().describe(INPUTS.groupName) },
    call: ({ name }) => called({ kind: "createGroup", name }),
  });

  return [organise, createGroup];
}

export function editGroupTool(called: Call) {
  return readOnly({
    name: EDIT_GROUP,
    about: ABOUT_EDIT_GROUP,
    input: {
      group: z.string().describe(INPUTS.presentName),
      name: z.string().optional().describe(INPUTS.newName),
      notes: z.string().optional().describe(INPUTS.notes),
      revision: whole().describe(INPUTS.revision),
    },
    call: ({ group, name, notes, revision }) =>
      called({
        kind: "editGroup",
        group,
        ...(name === undefined ? {} : { name }),
        ...(notes === undefined ? {} : { notes }),
        ...(revision === undefined ? {} : { revision }),
      }),
  });
}
