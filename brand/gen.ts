import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const OUT = import.meta.dir;
const ICON_DIR = join(OUT, "icons");

const CANVAS = "#18161F";
const RAISED = "#2C2938";
const TEXT = "#F5F3FA";
const ORANGE = "#FF9A2E";

const FAMILY_ID = "fs2";
const FAMILY_NAME = "Full Stop, built in";

type App = { id: string; file: string; label: string; color: string; brand: string };

const app = (id: string, file: string, label: string, color: string, brand = color): App => ({ id, file, label, color, brand });

const MARK = app("mark", "mark", "NoBS (installer)", "#8E7CF0", ORANGE);
const APPS: App[] = [
  app("start", "start", "NoBS Start", "#8E7CF0"),
  app("desktop-alt", "desktop", "NoBS Desktop (alternate)", "#4C8DF5"),
  app("files", "files", "NoBS Files", "#F5C543"),
  app("audio", "audio", "NoBS Audio Recorder", "#F2508A"),
  app("tasks", "tasks", "NoBS Tasks", "#22B8D6"),
  app("clean", "clean", "NoBS Clean", "#63C788"),
];
const ALL = [MARK, ...APPS];

const place = (inner: string, x: number, y: number, size: number) =>
  `<g transform="translate(${x} ${y}) scale(${size / 100})">${inner}</g>`;

const letterN = (c: string, x: number, y: number, w: number, h: number, stem: number, diag: number) =>
  `<path fill="${c}" d="M${x} ${y}h${stem}v${h}h${-stem}ZM${x + w - stem} ${y}h${stem}v${h}h${-stem}ZM${x} ${y}h${diag}L${x + w} ${y + h}h${-diag}Z"/>`;

const TASK_BARS = (c: string) =>
  `<path fill="${c}" d="M5 62.5H20A5 5 0 0 1 25 67.5V100H0V67.5A5 5 0 0 1 5 62.5ZM42.5 0H57.5A5 5 0 0 1 62.5 5V100H37.5V5A5 5 0 0 1 42.5 0ZM80 37.5H95A5 5 0 0 1 100 42.5V100H75V42.5A5 5 0 0 1 80 37.5Z"/>`;

const linear = (id: string, x1: number, y1: number, x2: number, y2: number, stops: [number, string][]) =>
  `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}">` +
  stops.map(([o, c]) => `<stop offset="${o}" stop-color="${c}"/>`).join("") +
  `</linearGradient>`;

const roundRect = (x: number, y: number, w: number, h: number, r: number) =>
  `M${x + r} ${y}H${x + w - r}A${r} ${r} 0 0 1 ${x + w} ${y + r}V${y + h - r}A${r} ${r} 0 0 1 ${x + w - r} ${y + h}H${x + r}A${r} ${r} 0 0 1 ${x} ${y + h - r}V${y + r}A${r} ${r} 0 0 1 ${x + r} ${y}Z`;

const brandSquare = (c: string, x: number, y: number, size = 48) =>
  `<rect x="${x}" y="${y}" width="${size}" height="${size}" rx="${size / 6}" fill="${c}"/>`;

const GLYPHS: Record<string, (white: string, colour: string, mono: boolean) => string> = {
  mark: (w, c) => letterN(w, 32, 64, 128, 128, 32, 44) + brandSquare(c, 176, 144),
  start: (w, c) =>
    [0, 1, 2]
      .flatMap((row) => [0, 1, 2].map((col) => [row, col]))
      .filter(([row, col]) => row + col < 4)
      .map(([row, col]) => `<rect x="${64 + col * 48}" y="${64 + row * 48}" width="32" height="32" rx="5" fill="${w}"/>`)
      .join("") + brandSquare(c, 160, 160),
  "desktop-alt": (w, c) => `<path fill="${w}" d="${roundRect(64, 48, 144, 80, 10)}"/>` + brandSquare(c, 112, 144),
  files: (w, c, mono) =>
    `<path fill="${w}" fill-rule="evenodd" d="M32 74A10 10 0 0 1 42 64H88L104 80H214A10 10 0 0 1 224 90V182A10 10 0 0 1 214 192H42A10 10 0 0 1 32 182Z${roundRect(154, 122, 60, 60, 13)}"/>` +
    (mono ? "" : brandSquare(c, 160, 128)),
  audio: (w, c) =>
    `<path fill="${w}" d="M53 112H80L128 80V192L80 160H53A5 5 0 0 1 48 155V117A5 5 0 0 1 53 112Z"/>` +
    brandSquare(c, 160, 112),
  tasks: (w, c) => place(TASK_BARS(w), 32, 64, 128) + brandSquare(c, 176, 144),
  clean: (w, c) => `<path fill="${w}" d="M128 128H192A64 64 0 1 1 128 64Z"/>` + brandSquare(c, 144, 64),
};

const draw = (a: App, mono: string | null, id: string) => {
  const build = GLYPHS[a.id];
  if (mono) return { defs: "", body: build(mono, mono, true) };
  return {
    defs: linear(`${id}-t`, 0, 8, 0, 248, [[0, "#343042"], [1, "#24212E"]]),
    body: `<rect x="8" y="8" width="240" height="240" rx="56" fill="url(#${id}-t)"/>` + build(TEXT, a.brand, false),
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
body{margin:0;padding:40px 48px 80px;background:#100F15;color:#D8D5E3;font:15px/1.5 Bahnschrift,"Segoe UI",system-ui,sans-serif;min-width:2340px}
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
.grid{display:grid;grid-template-columns:repeat(7,256px);gap:24px;padding:22px 24px 20px}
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
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>NoBS icon family</title><style>${CSS}</style></head><body>` +
  `<h1>NoBS icon family</h1>` +
  `<p class="lede">Dark app-canvas tile, white glyph, and one part of each glyph replaced by the brand square in the app colour. Every icon is shown at 256, 48, 32 and 16 px on the app canvas (#18161F) and on a light surface (#F3F3F3), in one colour, and at 24 px in a taskbar.</p>` +
  `<div class="swatches"><span><i style="background:${ORANGE}"></i>NoBS brand ${ORANGE}</span>` +
  APPS.map((a) => `<span><i style="background:${a.color}"></i>${a.label.replace("NoBS ", "")} ${a.color}</span>`).join("") +
  `</div><p class="lede">Suite colour system: orange belongs to the brand only; each app owns one hue, on the app canvas ${CANVAS} / ${RAISED}.</p>` +
  `<section>${strip("dark")}${strip("light")}` +
  `<div class="pair">${monoStrip("dark")}${monoStrip("light")}</div>` +
  `<div class="pair">${taskbar("dark")}${taskbar("light")}</div></section>` +
  `</body></html>`;

mkdirSync(ICON_DIR, { recursive: true });
for (const a of ALL) writeFileSync(join(ICON_DIR, `${a.file}.svg`), svgFile(a));
writeFileSync(join(OUT, "contact-sheet.html"), sheet);
console.log(`wrote ${ALL.length} icons to ${ICON_DIR} and contact-sheet.html`);
