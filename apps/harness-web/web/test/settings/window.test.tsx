import { renderToString } from "react-dom/server";
import { expect, test, vi } from "vitest";

import type { Settings as Shown } from "../../src/link/types";
import { SETTINGS_BATCHES } from "../fixtures/settings";

vi.mock("../../src/link/carrier", () => ({
  carrier: { subscribe: () => undefined, intend: () => undefined },
}));

vi.stubGlobal("window", { matchMedia: () => ({ matches: false }) });

const { ProgramRow } = await import("../../src/settings/ProgramRow");
const { ModeRow } = await import("../../src/settings/ModeRow");
const { ThemeRow } = await import("../../src/settings/ThemeRow");

function settingsOf(name: string): Shown {
  const change = SETTINGS_BATCHES[name]?.changes.find(({ kind }) => kind === "settings");

  if (change?.kind !== "settings") {
    throw new Error(`no settings in ${name}`);
  }

  return change.settings;
}

function wordsOf(html: string): string {
  return html
    .replaceAll(/<!-- -->/g, "")
    .replaceAll(/<[^>]+>/g, " ")
    .replaceAll(/\s+/g, " ")
    .trim();
}

test("an agent in trouble shows what is wrong and the command to copy", () => {
  const [missing, old, unusable] = settingsOf("troubled").harnesses.map((program) => {
    return renderToString(<ProgramRow program={program} />);
  });

  expect(wordsOf(missing ?? "")).toBe(
    "Fake agent CLI missing It was not found on your PATH. npm install -g fake-agent Copy",
  );

  expect(wordsOf(old ?? "")).toContain("Old agent 0.9.0 CLI too old fake-agent Version 0.9.0 is");
  expect(wordsOf(unusable ?? "")).toContain("CLI not working fake-agent It did not report its");
  expect(missing).toContain('aria-label="Copy the command for Fake agent"');
});

test("an agent that is ready offers no command", () => {
  const [ready] = settingsOf("usual").harnesses;

  expect(ready && wordsOf(renderToString(<ProgramRow program={ready} />))).toBe(
    "Fake agent 1.0.0 Ready fake-agent",
  );
});

test("a mode row says whose mode it is, what it does and what an agent gets", () => {
  const [row] = settingsOf("never-asks").modes;
  const html = row ? renderToString(<ModeRow row={row} />) : "";

  expect(html).toContain('aria-label="Permission mode for Fake agent: Bypass permissions"');
  expect(wordsOf(html)).toContain("Permission mode Fake agent Never asks. When an agent starts");
});

test("the theme says when it is forced and when it was not saved", () => {
  const wordsFor = (name: string): string => {
    return wordsOf(renderToString(<ThemeRow theme={settingsOf(name).appearance} />));
  };

  expect(wordsFor("usual")).toBe("Theme for every app System Light Dark");
  expect(wordsFor("forced")).toContain("Set by A_APPEARANCE for this run.");
  expect(wordsFor("unsaved")).toContain("Theme not saved: Permission denied (os error 13)");
});
