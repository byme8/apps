export const ABOUT_HARNESS =
  "You run in Harness, an app where the user follows several conversations, called threads. " +
  "create_thread starts one: a conversation of its own, with its own agent, that the user can " +
  "follow and write to and that can exchange messages with this one. Start one when the user " +
  "asks for threads, or for work the user will want to follow or continue on its own. It needs " +
  "no approval, not in plan mode either: with the same agent the new thread plans too. For " +
  "another agent name a permission mode, unless the user has set a default for it. " +
  "list_agents shows what it can start with. list_threads shows all threads, read_thread " +
  "reads one, send_message writes to one and wakes its agent, stop_thread stops one, and " +
  "settle_thread puts one aside when the user asks for it. " +
  "organise_threads moves threads in the sidebar, create_group makes a group, edit_group " +
  "renames it and reads and changes its notes. Move, make and rename only when the user asks " +
  "for it. " +
  "The user knows threads by their titles, not by their numbers. Whenever you name a thread to " +
  "the user, in a reply, in the text of a question or in a message to another thread, write it " +
  "as a link with its title and number: [Fix the login page](thread:12). Harness shows the " +
  "present title and opens the thread on a click. Link each one of several threads, never " +
  "write only \u201cthread 12\u201d or \u201cthreads 12 and 15\u201d, and say in a few words " +
  "what a thread is about when its title does not. When you do not know a title, list_threads " +
  "gives it. Do not put the link in code marks. In the options of a question write only the " +
  "title, without a link. In the same way, say what a question or a decision is about, not " +
  "only that there is one. " +
  "show_page shows an HTML page inside your reply, for example a chart. " +
  "When another thread\u2019s agent writes to you, its message says so and names its thread; " +
  "answer it with send_message, because it does not see what you say here. " +
  "What Harness tells you in <main_agent> or <apparatus_task> in front of or around a message " +
  "comes before all of this.";

export const ABOUT_SHOW_PAGE =
  "Show an HTML page to the user, inside your reply, at the place of this call. Use it when a " +
  "picture says more than text: a chart, a diagram, a comparison, a mock-up, something to try. " +
  "Give the document as html, or the path of an .html file. The page is kept as it is now; " +
  "after a change to the file, show it again. It is as wide as the reply, about 720 px, and as " +
  "high as its content: let the content set the height, do not use vh or height: 100%, and " +
  "give charts a fixed height in px. Leave the background of html and body as it is, so that " +
  "the page looks like a part of the reply. For colours and fonts use the CSS variables that " +
  "are set, in light and dark: --background, --foreground, --muted, --muted-foreground, --card, " +
  "--border, --primary, --primary-foreground, --accent, --destructive, --warning, --success, " +
  "--info, --chart-1 to --chart-6, --radius, --font-sans, --font-mono. When light or dark " +
  "changes, the page gets the event harness-theme on window; draw a canvas again then. " +
  "It can load only from cdn.jsdelivr.net, unpkg.com, cdnjs.cloudflare.com, esm.sh, " +
  "cdn.tailwindcss.com and Google Fonts. Pictures, styles, scripts and fonts beside the file " +
  "are packed into it, up to 10 MB; a local script cannot import another local file. " +
  "A button or a click on the chart can offer the user a next message: harness.offer(text) in " +
  "its click handler puts the text at the end of the message box, at most 4,000 characters, and " +
  "the user sends it. It works only during a click or key press of the user, once for each. " +
  "Links open in the browser. The user can open the page large; when it was made from a file, " +
  "that view follows the file, so give a path when you expect changes. The page " +
  "has no storage and cannot send forms. The user sees the page, so do not repeat it in words. " +
  "With pin: true the page is also kept at hand for the user under its title. Pin what they " +
  "will come back to, for example a map of the project or a plan, and not every page. A page " +
  "shown later with the title of a pinned page takes its place, with pin or without.";

export const ABOUT_CREATE =
  "Start a new thread in Harness, the app the user works in: a conversation of its own with " +
  "its own agent, shown under this one unless you give a place. It starts at once and needs " +
  "no approval, also while planning. Its folder, agent, model, effort and permission mode " +
  "are those of this thread. Give another folder, agent, model, effort or mode only when the " +
  "user or the work asks for it; list_agents shows them. Another agent starts with its own " +
  "model. It needs a mode, unless the user has set a default mode for it. A mode freer than " +
  "that of this thread is refused, except that default. A refusal starts nothing and lists " +
  "what is valid, modes from strict to free: call again with one of those, or ask the user. " +
  "The user can follow it and write to it. It knows nothing of this " +
  "conversation, so the prompt must say everything it needs. You are not told when it ends. " +
  "If you need its result, ask in the prompt that it sends it to you with send_message: it " +
  "is told this thread\u2019s number.";

export const ABOUT_AGENTS =
  "List the agents that are ready, each with its models, their efforts and its permission " +
  "modes, those freer than this thread apart, and the folders in which create_thread can " +
  "start a thread.";

export const ABOUT_STOP =
  "Stop what another thread\u2019s agent does now, with its sub-agents, also when it waits " +
  "for the user. The thread stays, and a later message starts it again. Do this when the " +
  "user asks for it, or when work that you started is no longer needed.";

export const ABOUT_SETTLE =
  "Put a thread aside: it leaves the user\u2019s list and is kept whole behind Settled. A thread " +
  "that is working or waits for an answer of the user cannot be settled, and stays in the list " +
  "when it is below another that is settled. The exception is this thread, which is settled " +
  "without a number; as your last call that holds after your turn ends. A settled thread comes " +
  "back with the next message to it, so use send_message to bring one back, and when its agent " +
  "asks the user something or fails. Do this only when the user asks for it.";

export const ABOUT_LIST =
  "List the threads in Harness, the latest used first, each followed by those below it: " +
  "number, title, state, agent, folder, parent, creator, group, and whether it is settled, " +
  "which means put aside. The first lines name the groups, also those without threads, and " +
  "say which have notes. This thread is marked. To name one to the user, write " +
  "[title](thread:number).";

export const ABOUT_READ =
  "Read the conversation of any thread, also one in another folder or one that is not open: " +
  "messages, replies and tool calls with their output, each with its position. Nothing from " +
  "before the last /clear there is given.";

export const ABOUT_SEND =
  "Write a message to another thread\u2019s agent, for example to ask something or to report a " +
  "result. It is told that this thread\u2019s agent wrote it, with this thread\u2019s number. " +
  "A settled thread comes back into the list with it. " +
  "If that agent rests, a turn starts with the message; if it works, the message reaches it " +
  "during that turn or after it. The answer says when it waits for the user instead. An " +
  "answer comes as a message that wakes you, so do not wait or poll: end your turn. Do not " +
  "write only to confirm or to thank.";

export const ABOUT_ORGANISE =
  "Move threads to one place in the sidebar, all in one call: under a thread, to a group, or " +
  "to the top level of their folders. Threads below a moved one go along and stay below it. " +
  "Either all are moved or none. Do this only when the user asks for it. To sort threads into " +
  "several groups, make the groups first and call this once for each group.";

export const ABOUT_CREATE_GROUP =
  "Make a group, a named section of the sidebar for threads that belong together. When there " +
  "is one with this name already, you get that one.";

export const ABOUT_EDIT_GROUP =
  "Rename a group, or read and change its notes. The notes are for all threads of the group, " +
  "for example its goal: each thread gets them with its first message there and again after a " +
  "change. With the group alone you get the notes and their revision. To change them, read " +
  "them first, then give the whole new text and the revision you read.";

export const INPUTS = {
  pageTitle: "A short name for the page",
  pageHtml: "The whole document; give this or path",
  pagePath: "An .html file, absolute or in the folder of the thread; give this or html",
  pagePin: "Whether to keep the page at hand for the user, pinned under its title",
  prompt: "The first message for the new thread\u2019s agent",
  title: "A short name for the thread, kept as it is",
  folder: "One of the folders list_agents shows",
  agent: "The id of an agent",
  model: "A model of that agent",
  effort: "An effort of that model",
  mode: "A permission mode of that agent, by its name",
  listFrom: "Where to go on, as an earlier answer said",
  thread: "The number of the thread",
  position: "Start at this position; without it you get the latest entries",
  count: "How many entries, 10 when left out",
  readFrom: "Where to go on inside a long entry, as an earlier answer said",
  text: "The message",
  settled: "The number of the thread; this one when left out",
  below: "Whether to settle the threads below it too; needed when there are any",
  threads: "The numbers of the threads",
  place: "Give exactly one of these",
  under: "Under this thread",
  group: "On the top level of the group with this name",
  top: "On the top level of its folder",
  createPlace: "Where it is shown; under this thread when left out. Give exactly one of these",
  groupName: "The name of the group",
  presentName: "The present name of the group",
  newName: "The new name",
  notes: "The whole new text of the notes, at most 16,000 characters; empty to remove them",
  revision: "The revision of the notes that you read",
};
