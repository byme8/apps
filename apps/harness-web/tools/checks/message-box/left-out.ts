import type { Browser } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { controlOf, is, openOptions, pickModel, thought } from "../support/around";
import { inRoom, messageOf, same, withPage } from "../support/threads";

const HIGH = "Options: Fake Large High";
const SMALL = "Options: Fake Small";
const NOTE = "Effort is not offered any more. Fake agent uses its default.";
const ENDED = "I clear both in the same place";

export function check(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const before = await withPage(browser, { room }, async (page) => {
      await messageOf(page).pressSequentially("a");
      await page.getByRole("button", { name: /^Options: Fake Large/ }).waitFor();

      const picker = await openOptions(page);

      await picker.getByRole("option", { name: "High" }).click();
      await page.keyboard.press("Escape");

      const faults = await is("the picked effort", () => controlOf(page), HIGH);

      await pickModel(page, "Fake Small");
      faults.push(...(await is("the picked model", () => controlOf(page), SMALL)));

      await thought(page);

      return faults;
    });

    const after = await withPage(browser, { room, folder: null }, async (page) => {
      await say(page, "think");
      await page.getByText(ENDED).nth(1).waitFor();

      return [
        ...same("the note", await page.getByText(NOTE, { exact: true }).count(), 1),
        ...(await is("the model at the end", () => controlOf(page), SMALL)),
      ];
    });

    return [...before, ...after];
  });
}
