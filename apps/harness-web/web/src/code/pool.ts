import { i18n, registerCustomCSSVariableTheme } from "@pierre/diffs";
import { WorkerPoolManager } from "@pierre/diffs/worker";
import DiffWorker from "@pierre/diffs/worker/worker.js?worker";

export const DIFF_THEME = "nobs";

const LONGEST_LINE = 1_000;
const HIDDEN = "{count, plural, one {Show # unchanged line} other {Show # unchanged lines}}";

let pool: WorkerPoolManager | undefined;

function start(): WorkerPoolManager {
  registerCustomCSSVariableTheme(DIFF_THEME, {});
  i18n.set({ messages: { unmodifiedLines: HIDDEN } });

  return new WorkerPoolManager(
    {
      workerFactory: () => new DiffWorker(),
      poolSize: 1,
      onWorkerError: (event) => {
        console.error("a diff is drawn without its worker", event);
      },
    },
    {
      theme: DIFF_THEME,
      preferredHighlighter: "shiki-js",
      tokenizeMaxLineLength: LONGEST_LINE,
    },
  );
}

export function diffPool(): WorkerPoolManager {
  pool ??= start();

  return pool;
}
