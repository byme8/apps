import { LIST } from "../../server/src/providers/fake/scenarios/tools/files";
import { HELP, REPLY, THOUGHTS } from "./support/words/long-words";
import {
  FOLDER,
  READ,
  EDIT,
  FILE,
  TESTS,
  LOG,
  NEEDS,
  YES,
  ALL_EDITS,
  ALL_TESTS,
  NO,
  COPY,
  CODE,
  AT_REST,
  CHANGED,
  row,
  said,
  permits,
  failed,
  tools,
  EDITED,
  NARROWER,
  LAYOUT,
  asks,
  type Words,
} from "./support/words/wording";

export type LeftOut = { what: string; stage: string; words?: RegExp; controls?: RegExp };

export const LEFT_OUT: LeftOut[] = [
  {
    what: "the copy button of a message, which the old lists leave out",
    stage: "02",
    controls: /^button "Copy the message"/,
  },
  {
    what: "model, effort and mode under the message",
    stage: "04",
    words: /(Default|Fake Large)( Medium)?(?= |$)/,
    controls: /^\w+ "Options: /,
  },
  {
    what: "the folder under the message, which today stands in the details card",
    stage: "07",
    words: /(?<=^| )\{folder\}(?= |$)/,
  },
  {
    what: "the headline of a new thread, which the old lists leave out",
    stage: "04",
    words: /What should we build in \S+ \?/,
    controls: /^button "Folder: /,
  },
];

const BAD_CHECK = "It does not compile: width has to be Pixels now. I correct that next.";

const REFUSED =
  "The agent refused to continue. Your last message and this reply are left out of the next turn.";

const CRASHED = [
  "Fake agent reported an error.",
  "The process has ended with the code 134.",
  "fatal: the heap is out of memory",
  "at read (agent/files.js:118:21)",
  "at open (agent/files.js:64:9)",
  "at turn (agent/main.js:402:13)",
];

const BUSY = "API Error: 529 The service is overloaded. Try again in a few minutes.";
const LEFT = "The fake agent has ended the server, as it was asked to.";
const LOGIN = "Fake agent is not signed in. Run fake-agent login in a terminal, then press Retry.";
const EXPIRED = "The login has expired. The fake agent only pretends this; Retry is enough.";

const HISTORY =
  "Here is the whole history of the file, from its first version on. In the first version";

const BEFORE_EDIT = [
  "I look at the list first.",
  READ,
  "resize keeps the old heights. I measure the rows again when the width changes.",
];

const REPLIED = said("reply", REPLY, [CODE, CODE, COPY]);

export const EVERY: Record<string, Words> = {
  start: { message: "", rows: [], below: [], controls: AT_REST },
  unknown: said("What can you do?", HELP, [COPY]),
  reply: REPLIED,
  "reply-code-hover": { ...REPLIED, hover: "Copy the code" },
  think: said("think", THOUGHTS, [COPY]),
  background: said(
    "background",
    [
      "cargo build --release",
      "The build runs in the background. I tell you when it is done.",
      "tail -1 build-1.log",
      "The build in the background is done, without warnings.",
    ],
    [row("cargo build --release"), row("tail -1 build-1.log"), COPY],
  ),
  edit: {
    ...permits(
      "edit",
      {
        rows: [...BEFORE_EDIT, `${EDIT} +4 -0 ${NEEDS}`],
        controls: [row(READ), row(EDIT)],
        head: `Allow this change? ${EDIT}`,
        about: ["Allow this change?", ...EDITED],
      },
      [YES, ALL_EDITS, NO],
    ),
    patch: CHANGED,
  },
  "edit-no": said(
    "edit no",
    [
      ...BEFORE_EDIT,
      `${EDIT} +4 -0 Rejected`,
      "All right, scroll.rs stays as it was. Shall I solve it another way?",
    ],
    [row(READ), row(EDIT), COPY],
  ),
  create: {
    ...permits(
      "create",
      {
        rows: [
          "The list has no description yet. I write a short one.",
          `Write docs/list.md +7 -0 ${NEEDS}`,
        ],
        controls: [row("Write docs/list.md")],
        head: "Allow creating this file? Write docs/list.md",
        about: ["Allow creating this file?", "Write docs/list.md", `${FOLDER}/docs/list.md`],
      },
      [YES, ALL_EDITS, NO],
    ),
    patch: ["The list draws only the rows in view."],
  },
  command: permits(
    "command",
    {
      rows: [`${TESTS} ${NEEDS}`],
      controls: [row(TESTS)],
      head: `Allow running this command? ${TESTS}`,
      about: ["Allow running this command?", TESTS, "Run the list's tests"],
    },
    [YES, ALL_TESTS, NO],
  ),
  failure: said(
    "failure yes",
    ["cargo check -p list Failed", BAD_CHECK],
    [row("cargo check -p list"), COPY],
  ),
  plan: said(
    "plan",
    [
      "This takes three steps.",
      "Plan 3 of 3 done",
      "Read how the list keeps its heights",
      "Measure the rows again after a resize",
      "Run the tests of the list",
      "Read 1 file and ran 1 command",
      "All three steps are done.",
    ],
    [row("Read 1 file and ran 1 command"), COPY],
  ),
  tools: tools(),
  "tools-open": tools(""),
  "tools-read": tools(READ, [FILE, LIST]),
  "tools-edit": { ...tools(EDIT, [FILE]), patch: CHANGED },
  "tools-command": tools("ls src/list", ["ls src/list", "mod.rs scroll.rs"]),
  permissions: {
    ...permits(
      "permissions",
      {
        rows: ["I need two things from you.", `${EDIT} +4 -0 ${NEEDS}`, `${LOG} ${NEEDS}`],
        controls: [row(EDIT), row(LOG)],
        head: `Allow this change? ${EDIT}`,
        more: "Request 1 of 2",
        about: ["Allow this change?", ...EDITED],
      },
      [YES, ALL_EDITS, NO],
    ),
    patch: CHANGED,
  },
  question: asks("question", { title: "Question: Width", text: NARROWER, action: "Submit" }),
  questions: asks("questions", {
    title: "Question: Layout, Parts",
    text: LAYOUT,
    action: "Next question",
  }),
  "questions-yes": said(
    "questions yes",
    ["Question: Layout, Parts", "The layout is Columns, with: Sidebar."],
    [row("Question: Layout, Parts"), COPY],
  ),
  withdrawn: said(
    "withdrawn",
    [
      "cargo clean -p list Withdrawn",
      "I no longer need the command.",
      "Question: Name Withdrawn",
      "I name the example long-list.",
    ],
    [row("cargo clean -p list"), row("Question: Name"), COPY],
  ),
  planmode: permits(
    "planmode",
    {
      rows: [`Carry out this plan ${NEEDS}`],
      controls: [row("Carry out this plan")],
      head: "Allow switching to another mode? Carry out this plan",
      about: [
        "Allow switching to another mode?",
        "Carry out this plan",
        "## Stop the list from jumping",
        "1. Return early from `resize` when the width is the same.",
        "2. Otherwise measure every row again.",
        "3. Run the tests of the list.",
      ],
    },
    [YES, NO],
  ),
  limit: said("limit", [HISTORY, "The reply ended at the token limit."], [COPY]),
  refusal: said("refusal", ["I cannot help with this.", REFUSED], [COPY]),
  error: failed("error", {
    said: "I look for the place where the list is measured.",
    about: ["Fake agent reported an error.", BUSY],
  }),
  signin: failed("signin", { about: [LOGIN, EXPIRED], message: "signin" }),
  crash: failed("crash", {
    said: "I start with the largest file. Its first half is",
    about: CRASHED,
    message: "crash",
  }),
  exit: failed("exit", {
    said: "The server ends after this sentence.",
    about: ["The connection to the agent server ended.", "The agent server has stopped.", LEFT],
    message: "exit",
  }),
};
