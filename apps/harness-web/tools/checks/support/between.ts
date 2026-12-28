import type { Page } from "../../../web/node_modules/@playwright/test";
import type { Batch, Change, Intent } from "../../../web/src/link/types";

export type Between = {
  change: (batch: Batch) => Batch | null;
  sent: Intent[];
};

export async function standBetween(page: Page, change: Between["change"]): Promise<Between> {
  const between: Between = { change, sent: [] };

  await page.routeWebSocket(/^ws:/, (toPage) => {
    const toApp = toPage.connectToServer();

    toPage.onMessage((said) => {
      between.sent.push(JSON.parse(String(said)) as Intent);
      toApp.send(said);
    });

    toApp.onMessage((said) => {
      const batch = between.change(JSON.parse(String(said)) as Batch);

      if (batch) {
        toPage.send(JSON.stringify(batch));
      }
    });
  });

  await page.reload();

  return between;
}

export function withChanges(batch: Batch, edit: (change: Change) => Change): Batch {
  return { ...batch, changes: batch.changes.map(edit) };
}
