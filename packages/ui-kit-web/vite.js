import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL(".", import.meta.url));
const { dependencies, peerDependencies } = JSON.parse(readFileSync(`${root}package.json`, "utf8"));

const NEVER_USED = [
  "@pierre/highlights",
  "@pierre/highlights/themes/loader",
  "@pierre/theming/themes",
  "shiki/engine/oniguruma",
  "shiki/wasm",
];

const ALIASES = [
  { find: /^shiki\/langs$/, replacement: `${root}src/code/languages.ts` },
  ...NEVER_USED.map((name) => ({
    find: new RegExp(`^${name}$`),
    replacement: `${root}src/code/leftOut.ts`,
  })),
];

export function uiKit() {
  return {
    name: "ui-kit-web",
    config: () => ({
      resolve: {
        alias: ALIASES,
        dedupe: Object.keys({ ...dependencies, ...peerDependencies }),
      },
      worker: { format: "es" },
    }),
    configResolved: ({ server }) => {
      server.fs.allow.push(root);
    },
  };
}
