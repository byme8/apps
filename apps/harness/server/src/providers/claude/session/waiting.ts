import { RequestError } from "../../../protocol";

const START_WAIT_S = 60;

const NOT_STARTED =
  `Claude Agent did not start within ${START_WAIT_S} seconds, so it was ended. ` +
  "Press Retry to start it again.";

export function within(wait: number, work: Promise<unknown>): Promise<unknown> {
  return Promise.race([work, new Promise((resolve) => setTimeout(resolve, wait))]);
}

export async function startedInTime(opening: Promise<void>, detail: () => string): Promise<void> {
  let timer: NodeJS.Timeout | undefined;

  const late = new Promise<never>((_, reject) => {
    timer = setTimeout(() => {
      reject(new RequestError("agent", NOT_STARTED, detail()));
    }, START_WAIT_S * 1000);
  });

  try {
    await Promise.race([opening, late]);
  } finally {
    clearTimeout(timer);
  }
}
