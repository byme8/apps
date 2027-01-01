import { RequestError } from "../protocol";

const START_WAIT_S = 60;

type Starting = { agent: string; detail: () => string };

export async function startedInTime(
  opening: Promise<void>,
  { agent, detail }: Starting,
): Promise<void> {
  let timer: NodeJS.Timeout | undefined;

  const late = new Promise<never>((_, reject) => {
    timer = setTimeout(() => {
      const message =
        `${agent} did not start within ${START_WAIT_S} seconds, so it was ended. ` +
        "Press Retry to start it again.";

      reject(new RequestError("agent", message, detail()));
    }, START_WAIT_S * 1000);
  });

  try {
    await Promise.race([opening, late]);
  } finally {
    clearTimeout(timer);
  }
}
