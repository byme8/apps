import { createCssVariablesTheme, createHighlighterCore } from "shiki/core";
import { createJavaScriptRegexEngine } from "shiki/engine/javascript";

import { bundledLanguages, type Language } from "@nobs/ui-kit-web/languages";
import type { Answer, Asked, Span } from "./spans";

const THEME = createCssVariablesTheme({ name: "nobs", variablePrefix: "--diffs-" });
const PLAIN = "var(--diffs-foreground)";
const LONGEST_LINE = 1_000;
const LONGEST_WORK_MS = 10_000;

const highlighter = createHighlighterCore({
  themes: [THEME],
  langs: [],
  engine: createJavaScriptRegexEngine({ forgiving: true }),
});

async function colored({ text, language }: Asked): Promise<Span[][]> {
  const shiki = await highlighter;

  await shiki.loadLanguage(bundledLanguages[language as Language]);

  const { tokens } = shiki.codeToTokens(text, {
    lang: language,
    theme: "nobs",
    tokenizeMaxLineLength: LONGEST_LINE,
    tokenizeTimeLimit: LONGEST_WORK_MS,
  });

  return tokens.map((line) =>
    line.map(({ content, color }) => ({
      text: content,
      color: color === PLAIN ? undefined : color,
    })),
  );
}

self.addEventListener("message", ({ data }: MessageEvent<Asked>) => {
  const answer = (lines: Answer["lines"]): void => {
    self.postMessage({ id: data.id, lines } satisfies Answer);
  };

  colored(data).then(answer, (error: unknown) => {
    console.error(error);
    answer(undefined);
  });
});
