import { z } from "zod";

import type { About, Ask, Called, HarnessCall, Place } from "../../protocol";
import { GIVE_TASK, REPORT, boardTools } from "./board/tools";
import { CREATE_GROUP, EDIT_GROUP, ORGANISE, editGroupTool, organiseTools } from "./groups";
import { place, thread, whole } from "./inputs";
import { type Answer, type Call, type ToolServer, answerOf, readOnly } from "./shared";
import {
  ABOUT_AGENTS,
  ABOUT_CREATE,
  ABOUT_LIST,
  ABOUT_READ,
  ABOUT_SEND,
  ABOUT_SETTLE,
  ABOUT_SHOW_PAGE,
  ABOUT_STOP,
  INPUTS,
} from "./texts";

export const HARNESS_SERVER = "harness";
export const SHOW_PAGE = "show_page";

const CREATE = "create_thread";
const AGENTS = "list_agents";
const LIST = "list_threads";
const READ = "read_thread";
const SEND = "send_message";
const STOP = "stop_thread";
const SETTLE = "settle_thread";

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
  [GIVE_TASK]: "giveTask",
  [REPORT]: "report",
};

const ANSWER_LINE = /^Thread (\d+): (.+)$/;

function answered({ text, failed, about }: Called): Answer {
  const value = about ? `Thread ${about.thread}: ${about.title}\n${text}` : text;

  return { ...answerOf(value), isError: failed };
}

function showPageTool(called: Call) {
  return readOnly({
    name: SHOW_PAGE,
    about: ABOUT_SHOW_PAGE,
    input: {
      title: z.string().min(1).describe(INPUTS.pageTitle),
      html: z.string().optional().describe(INPUTS.pageHtml),
      path: z.string().optional().describe(INPUTS.pagePath),
      pin: z.boolean().optional().describe(INPUTS.pagePin),
    },
    call: ({ title, html, path, pin }) =>
      called({
        kind: "showPage",
        title,
        ...(html === undefined ? {} : { html }),
        ...(path === undefined ? {} : { path }),
        ...(pin ? { pin } : {}),
      }),
  });
}

function createTool(called: Call) {
  return readOnly({
    name: CREATE,
    about: ABOUT_CREATE,
    input: {
      prompt: z.string().describe(INPUTS.prompt),
      title: z.string().optional().describe(INPUTS.title),
      folder: z.string().optional().describe(INPUTS.folder),
      agent: z.string().optional().describe(INPUTS.agent),
      model: z.string().optional().describe(INPUTS.model),
      effort: z.string().optional().describe(INPUTS.effort),
      mode: z.string().optional().describe(INPUTS.mode),
      place: place().optional().describe(INPUTS.createPlace),
    },
    call: ({ prompt, title, folder, agent, model, effort, mode, place }) =>
      called({
        kind: "createThread",
        prompt,
        ...(title === undefined ? {} : { title }),
        ...(folder === undefined ? {} : { folder }),
        ...(agent === undefined ? {} : { agent }),
        ...(model === undefined ? {} : { model }),
        ...(effort === undefined ? {} : { effort }),
        ...(mode === undefined ? {} : { mode }),
        ...(place === undefined ? {} : { place: place as Place }),
      }),
  });
}

function listTools(called: Call) {
  const agents = readOnly({
    name: AGENTS,
    about: ABOUT_AGENTS,
    input: {},
    call: () => called({ kind: "listAgents" }),
  });

  const threads = readOnly({
    name: LIST,
    about: ABOUT_LIST,
    input: { from: whole().describe(INPUTS.listFrom) },
    call: ({ from }) => called({ kind: "listThreads", ...(from === undefined ? {} : { from }) }),
  });

  return [agents, threads];
}

function readTool(called: Call) {
  return readOnly({
    name: READ,
    about: ABOUT_READ,
    input: {
      thread: thread(),
      position: whole().describe(INPUTS.position),
      count: z.number().int().min(1).optional().describe(INPUTS.count),
      from: whole().describe(INPUTS.readFrom),
    },
    call: ({ thread, position, count, from }) =>
      called({
        kind: "readThread",
        thread,
        ...(position === undefined ? {} : { position }),
        ...(count === undefined ? {} : { count }),
        ...(from === undefined ? {} : { from }),
      }),
  });
}

function talkTools(called: Call) {
  const send = readOnly({
    name: SEND,
    about: ABOUT_SEND,
    input: { thread: thread(), text: z.string().describe(INPUTS.text) },
    call: ({ thread, text }) => called({ kind: "sendMessage", thread, text }),
  });

  const stop = readOnly({
    name: STOP,
    about: ABOUT_STOP,
    input: { thread: thread() },
    call: ({ thread }) => called({ kind: "stopThread", thread }),
  });

  return [send, stop];
}

function settleTool(called: Call) {
  return readOnly({
    name: SETTLE,
    about: ABOUT_SETTLE,
    input: {
      thread: whole().describe(INPUTS.settled),
      below: z.boolean().optional().describe(INPUTS.below),
    },
    call: ({ thread, below }) =>
      called({
        kind: "settleThread",
        ...(thread === undefined ? {} : { thread }),
        ...(below === undefined ? {} : { below }),
      }),
  });
}

export function harnessTools(ask: Ask): ToolServer {
  const called: Call = async (what) => answered(await ask.call(what));

  const tools = [
    showPageTool(called),
    createTool(called),
    ...listTools(called),
    readTool(called),
    ...talkTools(called),
    settleTool(called),
    ...organiseTools(called),
    editGroupTool(called),
    ...boardTools(called),
  ];

  return { name: HARNESS_SERVER, tools };
}

export function aboutIn(answer: string): About | undefined {
  const [, thread, title] = ANSWER_LINE.exec(answer.split("\n", 1)[0] ?? "") ?? [];

  return thread && title ? { thread: Number(thread), title } : undefined;
}
