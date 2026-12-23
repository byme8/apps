import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const OUT = import.meta.dir;
const ICON_DIR = join(OUT, "icons");

const CANVAS = "#18161F";
const RAISED = "#2C2938";
const ORANGE = "#FF9A2E";
const WHITE = "#FFFFFF";
const SMOKE = "#2A1E4A";
const TILE: [number, string][] = [[0, "#42385C"], [1, "#1A1625"]];
const GLYPH: [number, string][] = [[0, WHITE], [1, "#E4DCF5"]];

const FAMILY_ID = "fs3";
const FAMILY_NAME = "Full Stop, lit";

type App = { id: string; file: string; label: string; color: string; brand: string };

const app = (id: string, file: string, label: string, color: string, brand = color): App => ({ id, file, label, color, brand });

const MARK = app("mark", "mark", "a (installer)", "#8E7CF0", ORANGE);
const APPS: App[] = [
  app("start", "start", "Start", "#8E7CF0"),
  app("desktop-alt", "desktop", "Desktop (alternate)", "#4C8DF5"),
  app("files", "files", "Files", "#F5C543"),
  app("audio", "audio", "Record", "#F2508A"),
  app("tasks", "tasks", "Tasks", "#22B8D6"),
  app("clean", "clean", "Clean", "#63C788"),
  app("git", "git", "Git", "#A0D94E"),
  app("whisper", "whisper", "Whisper", "#D56CF2"),
  app("harness", "harness", "Harness", "#FF6F59"),
];
const ALL = [MARK, ...APPS];

const DOT = 48;

const mix = (a: string, b: string, t: number) =>
  "#" +
  [1, 3, 5]
    .map((i) => Math.round(parseInt(a.slice(i, i + 2), 16) * (1 - t) + parseInt(b.slice(i, i + 2), 16) * t))
    .map((v) => v.toString(16).padStart(2, "0"))
    .join("")
    .toUpperCase();

type Stop = [number, string, number?];

const stops = (list: Stop[]) =>
  list.map(([o, c, a]) => `<stop offset="${o}" stop-color="${c}"${a === undefined ? "" : ` stop-opacity="${a}"`}/>`).join("");

const linear = (id: string, x1: number, y1: number, x2: number, y2: number, list: Stop[]) =>
  `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}">${stops(list)}</linearGradient>`;

const radial = (id: string, cx: number, cy: number, r: number, list: Stop[]) =>
  `<radialGradient id="${id}" gradientUnits="userSpaceOnUse" cx="${cx}" cy="${cy}" r="${r}">${stops(list)}</radialGradient>`;

const roundRect = (x: number, y: number, w: number, h: number, r: number) =>
  `M${x + r} ${y}H${x + w - r}A${r} ${r} 0 0 1 ${x + w} ${y + r}V${y + h - r}A${r} ${r} 0 0 1 ${x + w - r} ${y + h}H${x + r}A${r} ${r} 0 0 1 ${x} ${y + h - r}V${y + r}A${r} ${r} 0 0 1 ${x + r} ${y}Z`;

const rect = (p: string, x: number, y: number, w: number, h: number, r: number) =>
  `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" fill="${p}"/>`;

const soft = (p: string, d: string, width: number) =>
  `<path fill="${p}" stroke="${p}" stroke-width="${width}" stroke-linejoin="round" d="${d}"/>`;

const line = (p: string, d: string) =>
  `<path fill="none" stroke="${p}" stroke-width="32" stroke-linecap="round" stroke-linejoin="round" d="${d}"/>`;

type Glyph = { dot: [number, number]; shape: (p: string) => string; monoDot?: boolean };

const GLYPHS: Record<string, Glyph> = {
  mark: { dot: [176, 144], shape: (p) => line(p, "M48 176V80L144 176V80") },
  start: {
    dot: [160, 160],
    shape: (p) =>
      [0, 1, 2]
        .flatMap((row) => [0, 1, 2].map((col) => [row, col]))
        .filter(([row, col]) => row + col < 4)
        .map(([row, col]) => rect(p, 64 + col * 48, 64 + row * 48, 32, 32, 10))
        .join(""),
  },
  "desktop-alt": { dot: [104, 144], shape: (p) => rect(p, 56, 48, 144, 80, 20) },
  files: {
    dot: [160, 128],
    monoDot: false,
    shape: (p) =>
      `<path fill="${p}" fill-rule="evenodd" d="M32 84A20 20 0 0 1 52 64H80Q88 64 93.5 69.5L104 80H204A20 20 0 0 1 224 100V172A20 20 0 0 1 204 192H52A20 20 0 0 1 32 172Z${roundRect(152, 120, 64, 64, 22)}"/>`,
  },
  audio: { dot: [160, 104], shape: (p) => soft(p, "M56 108H82L120 80V176L82 148H56Z", 16) },
  tasks: {
    dot: [176, 144],
    shape: (p) => rect(p, 32, 144, 32, 48, 12) + rect(p, 80, 64, 32, 128, 12) + rect(p, 128, 112, 32, 80, 12),
  },
  clean: { dot: [150, 58], shape: (p) => soft(p, "M128 128H186A58 58 0 1 1 128 70Z", 12) },
  git: {
    dot: [136, 72],
    monoDot: false,
    shape: (p) =>
      soft(
        p,
        "M52 52H60V204H52A16 16 0 0 1 36 188V68A16 16 0 0 1 52 52Z" +
          "M100 52H204A16 16 0 0 1 220 68V188A16 16 0 0 1 204 204H100V185.66L153.66 132H170A26 26 0 0 0 196 106V86A26 26 0 0 0 170 60H150A26 26 0 0 0 124 86V102.34L100 126.34Z",
        8,
      ),
  },
  whisper: {
    dot: [104, 104],
    shape: (p) =>
      rect(p, 34, 104, 24, 48, 12) + rect(p, 68, 72, 24, 112, 12) + rect(p, 164, 72, 24, 112, 12) + rect(p, 198, 104, 24, 48, 12),
  },
  harness: {
    dot: [142, 150],
    shape: (p) =>
      `<path fill="none" stroke="${p}" stroke-width="26" stroke-linecap="round" stroke-linejoin="round" d="M66 82L118 128L66 174"/>`,
  },
};

const draw = (a: App, mono: string | null, id: string) => {
  const { dot, shape, monoDot = true } = GLYPHS[a.id];
  const [x, y] = dot;
  if (mono) return { defs: "", body: shape(mono) + (monoDot ? rect(mono, x, y, DOT, DOT, 14) : "") };
  const c = a.brand;
  const [cx, cy] = [x + DOT / 2, y + DOT / 2];
  return {
    defs:
      linear(`${id}-t`, 0, 8, 0, 248, TILE) +
      radial(`${id}-g`, cx, cy, 176, [[0, c, 0.6], [0.4, c, 0.22], [1, c, 0]]) +
      linear(`${id}-r`, 0, 8, 0, 150, [[0, WHITE, 0.3], [1, WHITE, 0]]) +
      linear(`${id}-w`, 0, 48, 0, 208, GLYPH) +
      linear(`${id}-a`, x, y, x + DOT, y + DOT, [[0, mix(c, WHITE, 0.5)], [0.55, c], [1, mix(c, SMOKE, 0.22)]]),
    body:
      `<rect x="8" y="8" width="240" height="240" rx="64" fill="url(#${id}-t)"/>` +
      `<rect x="8" y="8" width="240" height="240" rx="64" fill="url(#${id}-g)"/>` +
      `<rect x="9" y="9" width="238" height="238" rx="63" fill="none" stroke="url(#${id}-r)" stroke-width="2"/>` +
      shape(`url(#${id}-w)`) +
      rect(`url(#${id}-a)`, x, y, DOT, DOT, 14),
  };
};

const art = (a: App, mono: string | null) => draw(a, mono, `${FAMILY_ID}-${a.id}${mono ? "-m" : ""}`);

const svgFile = (a: App) => {
  const { defs, body } = art(a, null);
  return (
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256">\n` +
    `  <title>${a.label} (${FAMILY_NAME})</title>\n` +
    (defs ? `  <defs>${defs}</defs>\n` : "") +
    `  ${body}\n</svg>\n`
  );
};

const inline = (a: App, size: number, mono: string | null = null) => {
  const { defs, body } = art(a, mono);
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="${size}" height="${size}" role="img" aria-label="${a.label}">${defs ? `<defs>${defs}</defs>` : ""}${body}</svg>`;
};

const strip = (tone: "dark" | "light") =>
  `<div class="strip ${tone}"><div class="grid">` +
  ALL.map(
    (a) =>
      `<figure><figcaption>${a.label}</figcaption>${inline(a, 256)}` +
      `<div class="sizes">${[48, 32, 16].map((s) => `<span>${inline(a, s)}<i>${s}</i></span>`).join("")}</div></figure>`,
  ).join("") +
  `</div></div>`;

const monoStrip = (tone: "dark" | "light") => {
  const ink = tone === "dark" ? "#FFFFFF" : CANVAS;
  return (
    `<div class="strip ${tone} mono"><b>One colour</b>` +
    [48, 16].map((s) => `<div class="row">${ALL.map((a) => inline(a, s, ink)).join("")}</div>`).join("") +
    `</div>`
  );
};

const taskbar = (tone: "dark" | "light") =>
  `<div class="taskbar ${tone}"><div class="tray">` +
  ALL.map(
    (a, i) => `<span class="btn${i === 1 ? " active" : ""}${i === 3 || i === 5 ? " running" : ""}">${inline(a, 24)}</span>`,
  ).join("") +
  `</div><div class="clock">14:32<br>15/11/2026</div></div>`;

const CSS = `
*{box-sizing:border-box}
body{margin:0;padding:40px 48px 80px;background:#100F15;color:#D8D5E3;font:15px/1.5 Bahnschrift,"Segoe UI",system-ui,sans-serif;min-width:${ALL.length * 280 + 380}px}
h1{margin:0 0 6px;color:#F5F3FA;font-size:34px;font-weight:600;letter-spacing:.01em}
p{margin:0;max-width:1100px}
.lede{color:#9590A6;margin-bottom:18px}
.swatches{display:flex;gap:10px;flex-wrap:wrap;margin-bottom:8px}
.swatches span{display:flex;align-items:center;gap:8px;background:#1F1D29;border:1px solid #322F40;border-radius:8px;padding:6px 12px 6px 8px;font-size:13px}
.swatches i{width:18px;height:18px;border-radius:5px;display:block}
section{margin-top:56px;padding-top:28px;border-top:1px solid #322F40}
.strip{border-radius:14px;margin-bottom:16px}
.strip.dark{background:#18161F;border:1px solid #322F40;color:#9590A6}
.strip.light{background:#F3F3F3;border:1px solid #F3F3F3;color:#5C5870}
.grid{display:grid;grid-template-columns:repeat(${ALL.length},256px);gap:24px;padding:22px 24px 20px}
figure{margin:0}
figcaption{font-size:13px;margin-bottom:10px}
figure>svg,.sizes svg,.row svg,.btn svg{display:block}
.sizes{display:flex;align-items:flex-end;gap:22px;margin-top:16px;height:66px}
.sizes span{display:flex;flex-direction:column;align-items:center;gap:4px}
.sizes i{font-style:normal;font-size:11px;opacity:.75}
.pair{display:grid;grid-template-columns:1fr 1fr;gap:16px;margin-bottom:16px}
.pair .strip{margin:0}
.mono{display:flex;align-items:center;gap:36px;padding:16px 24px}
.mono b{font-weight:400;font-size:13px;width:80px}
.row{display:flex;align-items:center;gap:20px}
.taskbar{height:48px;border-radius:10px;display:flex;align-items:center;position:relative;font:12px/1.25 "Segoe UI",system-ui,sans-serif}
.taskbar.dark{background:#1C1C1C;border-top:1px solid #343434;color:#FFFFFF}
.taskbar.light{background:#F3F3F3;border-top:1px solid #DADADA;color:#1B1B1B}
.tray{margin:0 auto;display:flex;gap:4px}
.btn{width:40px;height:40px;border-radius:5px;display:flex;align-items:center;justify-content:center;position:relative}
.btn::after{content:"";position:absolute;bottom:1px;left:50%;height:3px;border-radius:2px;transform:translateX(-50%)}
.btn.running::after{width:6px;background:#8A8A8A}
.btn.active::after{width:16px;background:#7668B8}
.taskbar.dark .btn.active{background:rgba(255,255,255,.07)}
.taskbar.light .btn.active{background:rgba(255,255,255,.75);box-shadow:0 0 0 1px rgba(0,0,0,.06)}
.clock{position:absolute;right:16px;text-align:right}
`;

const sheet =
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>a icon family</title><style>${CSS}</style></head><body>` +
  `<h1>a icon family</h1>` +
  `<p class="lede">Smoky purple tile, soft white glyph, and one part of each glyph replaced by the brand square in the app colour, which lights the tile around it. Every icon is shown at 256, 48, 32 and 16 px on the app canvas (#18161F) and on a light surface (#F3F3F3), in one colour, and at 24 px in a taskbar.</p>` +
  `<div class="swatches"><span><i style="background:${ORANGE}"></i>a brand ${ORANGE}</span>` +
  APPS.map((a) => `<span><i style="background:${a.color}"></i>${a.label} ${a.color}</span>`).join("") +
  `</div><p class="lede">Suite colour system: orange belongs to the brand only; each app owns one hue, on the app canvas ${CANVAS} / ${RAISED}.</p>` +
  `<section>${strip("dark")}${strip("light")}` +
  `<div class="pair">${monoStrip("dark")}${monoStrip("light")}</div>` +
  `<div class="pair">${taskbar("dark")}${taskbar("light")}</div></section>` +
  `</body></html>`;

mkdirSync(ICON_DIR, { recursive: true });
for (const a of ALL) writeFileSync(join(ICON_DIR, `${a.file}.svg`), svgFile(a));
writeFileSync(join(OUT, "contact-sheet.html"), sheet);
console.log(`wrote ${ALL.length} icons to ${ICON_DIR} and contact-sheet.html`);
