import { webkit } from "../../web/node_modules/@playwright/test";
import { fetched, forgetCopy } from "./support/carrier/network";

const CHART = "a chart";

export const engines = [webkit];

export async function check(): Promise<string[]> {
  let isUp = true;

  const server = Bun.serve({
    port: 0,
    fetch: () => (isUp ? new Response(CHART) : new Response("down", { status: 503 })),
  });

  const address = `http://127.0.0.1:${server.port}/chart.js`;
  const faults: string[] = [];

  const look = async (when: string): Promise<void> => {
    const { status, body } = await fetched(address);

    if (status !== 200 || body.toString() !== CHART) {
      faults.push(`${when}: ${status} ${body.toString()}`);
    }
  };

  try {
    await look("the network answers");
    isUp = false;
    await look("the host is down");
    await server.stop(true);
    await look("nobody answers");
  } finally {
    await server.stop(true);
    forgetCopy(address);
  }

  return faults;
}
