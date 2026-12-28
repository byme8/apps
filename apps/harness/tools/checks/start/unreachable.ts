import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import type { Browser } from "../../../web/node_modules/@playwright/test";
import { is } from "../support/around";
import { LOG } from "../support/driving";
import { inRoom, rowNames, same, withPage } from "../support/threads";

const TOLD = "a second start cannot reach this one: ";

export function check(browser: Browser): Promise<string[]> {
  return inRoom((room) => {
    mkdirSync(join(room.data, "instance.json"), { recursive: true });

    return withPage(browser, { room }, async (page) => {
      const said = readFileSync(join(room.root, LOG), "utf8");
      const lines = said.split("\n").filter((line) => line.startsWith(TOLD));

      return [
        ...same("the lines on stderr", lines.length, 1),
        ...same("it gives a reason", (lines[0] ?? "").length > TOLD.length, true),
        ...(await is(
          "the rows of a window that works",
          async () => (await rowNames(page)).length,
          2,
        )),
      ];
    });
  });
}
