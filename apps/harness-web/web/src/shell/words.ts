export const isMac = navigator.platform.startsWith("Mac");

const COMMAND = isMac ? "Cmd" : "Ctrl";

export const NEW_THREAD_TIP = `New thread (${COMMAND}+N)`;
export const THREADS_TIP = `Threads (${COMMAND}+B)`;
export const DETAILS_TIP = `Thread details (${COMMAND}+Shift+B)`;
export const CITE_KEYS = `${COMMAND}+K`;
