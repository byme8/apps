export const OUTPUT = Array.from(
  { length: 30 },
  (_, at) => `ok ${at + 1} - the total of week ${at + 1} is right`,
).join("\n");

const RULES = Array.from({ length: 24 }, (_, at) => `- Rule ${at + 1} stays as it is.`);

const LONG = [
  "You read the weekly reports and answer questions about them, one at a time, in the language",
  "of the person who asks, and you always name the report and the page that the answer is from.",
].join(" ");

export const BEFORE = ["# Report reader", "", LONG, "", ...RULES, "", "Guess a total.", ""].join(
  "\n",
);

export const AFTER = [
  "# Report reader",
  "",
  LONG.replace("one at a time", "several at once"),
  "",
  ...RULES,
  "",
  "Never guess a total.",
  "Say when a number is missing.",
  "",
].join("\n");

export const PATCH = `--- a/total.ts
+++ b/total.ts
@@ -1,8 +1,9 @@
 import { weeks } from "./weeks";

-export function total(): number {
-  return weeks.reduce((sum, week) => sum + week.pages, 0);
+export function total(from = 0): number {
+  const counted = weeks.slice(from);
+  return counted.reduce((sum, week) => sum + week.pages, 0);
 }

 export const first = weeks[0];
 export const last = weeks.at(-1);
`.replaceAll("\n\n", "\n \n");
