export type Subject = "window" | readonly [string, ...string[]];

const CONVERSATION = '[data-testid="conversation"]';
const RUN = '[role="region"][aria-label="Sub-agent"]';

export const ENTRIES = `${CONVERSATION} :is([data-entry], [role="status"])`;
export const LAST_ENTRY = `${CONVERSATION} [data-entry] >> nth=-1`;
export const MESSAGE_BOX = 'main .column:not([data-entry]):has([aria-label="Send"], textarea)';
export const FOOT = "main .column:not([data-entry])";
export const TITLE = 'main header button[aria-label^="Actions for"]';
export const TOP_ROW = "main > header";
export const DETAILS = '[aria-label="Thread details"]:is(aside, [role="dialog"])';
export const RUN_HEAD = `${RUN} > :first-child`;
export const RUN_FOOT = `${RUN} > :last-child`;
export const LARGE = "main section:has(> header)";
export const TERMINAL = 'section[aria-label="Terminal"]';
export const LIST = '[role="treeitem"]';
export const LIST_TOOLS = '[data-sidebar] [aria-label="Search threads"]';
export const NEW_THREAD = '[data-sidebar] button[aria-label="New thread"]';
export const DIALOG = '[role="dialog"], [role="alertdialog"]';
export const HEADLINE = "main h2";
export const QUEUE = "main section.column:not([data-entry])";
export const THREADS_OVER = '[data-testid="threads-over"] [data-sidebar] > :first-child';
export const USAGE = "[data-usage] > header, [data-usage] > div > div";
