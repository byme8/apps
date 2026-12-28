import { tool } from "@anthropic-ai/claude-agent-sdk";
import { z } from "zod";

import type { Ask, Called, HarnessCall, Place } from "../../../protocol";
import {
  ABOUT_AGENTS,
  ABOUT_CREATE,
  ABOUT_CREATE_GROUP,
  ABOUT_EDIT_GROUP,
  ABOUT_LIST,
  ABOUT_ORGANISE,
  ABOUT_READ,
  ABOUT_SEND,
  ABOUT_SETTLE,
  ABOUT_SHOW_PAGE,
  ABOUT_STOP,
  INPUTS,
} from "./harness-texts";

export const SHOW_PAGE = "show_page";

const CREATE = "create_thread";
const AGENTS = "list_agents";
const LIST = "list_threads";
const READ = "read_thread";
const SEND = "send_message";
const STOP = "stop_thread";
const SETTLE = "settle_thread";
const ORGANISE = "organise_threads";
const CREATE_GROUP = "create_group";
const EDIT_GROUP = "edit_group";

export const KIND_OF: Record<string, HarnessCall["kind"]> = {
  [SHOW_PAGE]: "showPage",
  [CREATE]: "createThread",
  [AGENTS]: "listAgents",
  [LIST]: "listThreads",
  [READ]: "readThread",
  [SEND]: "sendMessage",
  [STOP]: "stopThread",
  [SETTLE]: "settleThread",
  [ORGANISE]: "organiseThreads",
  [CREATE_GROUP]: "createGroup",
  [EDIT_GROUP]: "editGroup",
};

const READ_ONLY = { annotations: { readOnlyHint: true } };

function answered({ text, failed, about }: Called) {
  const value = about ? `Thread ${about.thread}: ${about.title}\n${text}` : text;

  return { content: [{ type: "text" as const, text: value }], isError: failed };
}

type Call = (what: HarnessCall) => Promise<ReturnType<typeof answered>>;

function whole() {
  return z.number().int().min(0).optional();
}

function thread() {
  return z.number().int().min(0).describe(INPUTS.thread);
}

function place() {
  return z
    .object({
      under: z.number().int().min(0).optional().describe(INPUTS.under),
      group: z.string().optional().describe(INPUTS.group),
      top: z.boolean().optional().describe(INPUTS.top),
    })
    .describe(INPUTS.place);
}

function showPageTool(called: Call) {
  return tool(
    SHOW_PAGE,
    ABOUT_SHOW_PAGE,
    {
      title: z.string().min(1).describe(INPUTS.pageTitle),
      html: z.string().optional().describe(INPUTS.pageHtml),
      path: z.string().optional().describe(INPUTS.pagePath),
    },
    ({ title, html, path }) =>
      called({
        kind: "showPage",
        title,
        ...(html === undefined ? {} : { html }),
        ...(path === undefined ? {} : { path }),
      }),
    READ_ONLY,
  );
}

function createTool(called: Call) {
  return tool(
    CREATE,
    ABOUT_CREATE,
    {
      prompt: z.string().describe(INPUTS.prompt),
      title: z.string().optional().describe(INPUTS.title),
      folder: z.string().optional().describe(INPUTS.folder),
      agent: z.string().optional().describe(INPUTS.agent),
      model: z.string().optional().describe(INPUTS.model),
      effort: z.string().optional().describe(INPUTS.effort),
      place: place().optional().describe(INPUTS.createPlace),
    },
    ({ prompt, title, folder, agent, model, effort, place }) =>
      called({
        kind: "createThread",
        prompt,
        ...(title === undefined ? {} : { title }),
        ...(folder === undefined ? {} : { folder }),
        ...(agent === undefined ? {} : { agent }),
        ...(model === undefined ? {} : { model }),
        ...(effort === undefined ? {} : { effort }),
        ...(place === undefined ? {} : { place: place as Place }),
      }),
    READ_ONLY,
  );
}

function listTools(called: Call) {
  const agents = tool(AGENTS, ABOUT_AGENTS, {}, () => called({ kind: "listAgents" }), READ_ONLY);

  const threads = tool(
    LIST,
    ABOUT_LIST,
    { from: whole().describe(INPUTS.listFrom) },
    ({ from }) => called({ kind: "listThreads", ...(from === undefined ? {} : { from }) }),
    READ_ONLY,
  );

  return [agents, threads];
}

function readTool(called: Call) {
  return tool(
    READ,
    ABOUT_READ,
    {
      thread: thread(),
      position: whole().describe(INPUTS.position),
      count: z.number().int().min(1).optional().describe(INPUTS.count),
      from: whole().describe(INPUTS.readFrom),
    },
    ({ thread, position, count, from }) =>
      called({
        kind: "readThread",
        thread,
        ...(position === undefined ? {} : { position }),
        ...(count === undefined ? {} : { count }),
        ...(from === undefined ? {} : { from }),
      }),
    READ_ONLY,
  );
}

function talkTools(called: Call) {
  const send = tool(
    SEND,
    ABOUT_SEND,
    { thread: thread(), text: z.string().describe(INPUTS.text) },
    ({ thread, text }) => called({ kind: "sendMessage", thread, text }),
    READ_ONLY,
  );

  const stop = tool(
    STOP,
    ABOUT_STOP,
    { thread: thread() },
    ({ thread }) => called({ kind: "stopThread", thread }),
    READ_ONLY,
  );

  return [send, stop];
}

function settleTool(called: Call) {
  return tool(
    SETTLE,
    ABOUT_SETTLE,
    {
      thread: whole().describe(INPUTS.settled),
      below: z.boolean().optional().describe(INPUTS.below),
    },
    ({ thread, below }) =>
      called({
        kind: "settleThread",
        ...(thread === undefined ? {} : { thread }),
        ...(below === undefined ? {} : { below }),
      }),
    READ_ONLY,
  );
}

function organiseTools(called: Call) {
  const organise = tool(
    ORGANISE,
    ABOUT_ORGANISE,
    {
      threads: z.array(z.number().int().min(0)).min(1).describe(INPUTS.threads),
      place: place(),
    },
    ({ threads, place }) => called({ kind: "organiseThreads", threads, place: place as Place }),
    READ_ONLY,
  );

  const createGroup = tool(
    CREATE_GROUP,
    ABOUT_CREATE_GROUP,
    { name: z.string().describe(INPUTS.groupName) },
    ({ name }) => called({ kind: "createGroup", name }),
    READ_ONLY,
  );

  return [organise, createGroup];
}

function editGroupTool(called: Call) {
  return tool(
    EDIT_GROUP,
    ABOUT_EDIT_GROUP,
    {
      group: z.string().describe(INPUTS.presentName),
      name: z.string().optional().describe(INPUTS.newName),
      notes: z.string().optional().describe(INPUTS.notes),
      revision: whole().describe(INPUTS.revision),
    },
    ({ group, name, notes, revision }) =>
      called({
        kind: "editGroup",
        group,
        ...(name === undefined ? {} : { name }),
        ...(notes === undefined ? {} : { notes }),
        ...(revision === undefined ? {} : { revision }),
      }),
    READ_ONLY,
  );
}

export function toolsFor(ask: Ask) {
  const called: Call = async (what) => answered(await ask.call(what));

  return [
    showPageTool(called),
    createTool(called),
    ...listTools(called),
    readTool(called),
    ...talkTools(called),
    settleTool(called),
    ...organiseTools(called),
    editGroupTool(called),
  ];
}
