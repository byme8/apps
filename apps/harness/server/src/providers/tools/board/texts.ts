export const ABOUT_GIVE_TASK =
  "Give a part of the user\u2019s wish to a thread as a task. It works only in the main thread " +
  "of Apparatus. Without thread it starts a new thread, and folder is then required; with " +
  "thread it sends the prompt to that one and makes it a task, which keeps its folder, agent, " +
  "model and place. First compare the part with list_threads, and continue a thread that fits. " +
  "The agent of the task knows nothing of this conversation, so the prompt must say everything " +
  "it needs. The task works on its own and reports to the board, where the user follows it: do " +
  "not wait for it and do not ask it. A refusal changes nothing.";

export const ABOUT_REPORT =
  "Say on the user\u2019s board where this task stands. It works only in a thread that was given " +
  "as a task. Call it before each turn ends; the label counts when the turn ends, the line shows " +
  "at once. A later call in the same turn replaces the earlier one.";

export const TASK_INPUTS = {
  prompt: "The task, complete, in the words of the user where they matter",
  how:
    "investigate: find out and propose, change no file before the user agrees in that thread; " +
    "do: do the work",
  thread: "The number of a thread that fits; left out, a new one starts",
  folder: "The folder of the project, one of those that list_agents shows; only for a new thread",
  group:
    "The name of an existing group that fits; only for a new thread, which else is on the top " +
    "level of its folder",
  after:
    "The numbers of tasks whose result this one needs; only for a new thread, which then waits " +
    "and starts by itself when the user has marked all of them as done",
  title: "A short name for a new thread, kept as it is",
  agent: "The id of an agent, only for a new thread and when the user asks for it",
  model: "A model of that agent, only for a new thread and when the user asks for it",
  effort: "An effort of that model, only for a new thread and when the user asks for it",
  label:
    "ready: a plain yes of the user is enough to go on; decide: the user must choose or answer; " +
    "check: complete, only the user\u2019s look is left; parked: stopped on purpose or waiting " +
    "for something else; working: a command in the background goes on after this turn",
  line:
    "At most 120 characters, one line: the next step for ready, the question for decide, what to " +
    "look at for check, the reason for parked, what is being done for working",
  progress: "How far it is, at most 40 characters, for example \u201c3 of 5 files\u201d",
  isRisky: "true when the next step commits, pushes, deploys, deletes or sends something out",
};
