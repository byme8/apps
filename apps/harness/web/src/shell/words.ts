import { isMac } from "@nobs/ui-kit-web/platform";

const COMMAND = isMac ? "Cmd" : "Ctrl";

export const NEW_THREAD_TIP = `New thread (${COMMAND}+N)`;
export const THREADS_TIP = `Threads (${COMMAND}+B)`;
export const DETAILS_TIP = `Thread details (${COMMAND}+Shift+B)`;
export const USAGE_TIP = `Usage (${COMMAND}+U)`;
export const CITE_KEYS = `${COMMAND}+K`;
export const FIELD_KEYS = `Enter cites, ${COMMAND}+Enter forks`;
export const CITE_ONLY_KEYS = "Enter cites";
export const FORK_TIP = `Ask in a new thread that knows this conversation (${COMMAND}+Enter)`;
