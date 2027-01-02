import { z } from "zod";

import { HOWS, REPORT_LABELS } from "../../../protocol/calls";
import { whole } from "../inputs";
import { type Call, readOnly } from "../shared";
import { ABOUT_GIVE_TASK, ABOUT_REPORT, TASK_INPUTS } from "./texts";

export const GIVE_TASK = "give_task";
export const REPORT = "report";

function giveTaskTool(called: Call) {
  return readOnly({
    name: GIVE_TASK,
    about: ABOUT_GIVE_TASK,
    input: {
      prompt: z.string().describe(TASK_INPUTS.prompt),
      how: z.enum(HOWS).describe(TASK_INPUTS.how),
      thread: whole().describe(TASK_INPUTS.thread),
      folder: z.string().optional().describe(TASK_INPUTS.folder),
      group: z.string().optional().describe(TASK_INPUTS.group),
      after: z.array(z.number().int().nonnegative()).optional().describe(TASK_INPUTS.after),
      title: z.string().optional().describe(TASK_INPUTS.title),
      agent: z.string().optional().describe(TASK_INPUTS.agent),
      model: z.string().optional().describe(TASK_INPUTS.model),
      effort: z.string().optional().describe(TASK_INPUTS.effort),
    },
    call: ({ prompt, how, thread, folder, group, after, title, agent, model, effort }) =>
      called({
        kind: "giveTask",
        prompt,
        how,
        ...(thread === undefined ? {} : { thread }),
        ...(folder === undefined ? {} : { folder }),
        ...(group === undefined ? {} : { group }),
        ...(after === undefined ? {} : { after }),
        ...(title === undefined ? {} : { title }),
        ...(agent === undefined ? {} : { agent }),
        ...(model === undefined ? {} : { model }),
        ...(effort === undefined ? {} : { effort }),
      }),
  });
}

function reportTool(called: Call) {
  return readOnly({
    name: REPORT,
    about: ABOUT_REPORT,
    input: {
      label: z.enum(REPORT_LABELS).describe(TASK_INPUTS.label),
      line: z.string().describe(TASK_INPUTS.line),
      progress: z.string().optional().describe(TASK_INPUTS.progress),
      is_risky: z.boolean().optional().describe(TASK_INPUTS.isRisky),
    },
    call: ({ label, line, progress, is_risky }) =>
      called({
        kind: "report",
        label,
        line,
        ...(progress === undefined ? {} : { progress }),
        ...(is_risky === undefined ? {} : { isRisky: is_risky }),
      }),
  });
}

export function boardTools(called: Call) {
  return [giveTaskTool(called), reportTool(called)];
}
