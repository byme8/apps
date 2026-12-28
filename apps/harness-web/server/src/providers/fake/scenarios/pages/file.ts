import { create, edit } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { callHarness, say, use, write } from "../../script/steps";
import { dedentFile } from "../../script/text";
import PAGE from "./build.html" with { type: "text" };

const FOLDER = "page-demo";
const PAGE_PATH = `${FOLDER}/build.html`;
const STYLE_PATH = `${FOLDER}/build.css`;

const STYLE = dedentFile(`
  :root {
    --bar: var(--chart-1);
  }
  h1 img {
    vertical-align: -3px;
  }
  .dim {
    color: var(--muted-foreground);
  }
  table {
    width: 100%;
  }
  .bar {
    background: var(--bar);
    border-radius: 3px;
    height: 10px;
  }
`);

const GREEN_STYLE = STYLE.replace("var(--chart-1)", "var(--success)");

const MARK = dedentFile(`
  <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20">
    <rect width="20" height="20" rx="5" fill="#d97706" />
    <path d="M6 14V9m4 5V5m4 9v-3" stroke="#fff" stroke-width="2" stroke-linecap="round" />
  </svg>
`);

const SCRIPT = dedentFile(`
  const names = ["gpui", "tauri", "wry", "tokio", "syn", "serde", "regex", "image", "ureq", "zip"];
  const crates = Array.from({ length: 40 }, (_, at) => ({
    name: at < names.length ? names[at] : \`crate-\${at + 1}\`,
    seconds: Math.round(420 / (at + 6)) / 10,
  }));
  const table = document.getElementById("crates");
  let isByName = false;
  function draw() {
    const compare = (one, other) =>
      isByName ? one.name.localeCompare(other.name) : other.seconds - one.seconds;
    const rows = crates.sort(compare).map(
      ({ name, seconds }) =>
        \`<tr><td>\${name}</td><td>\${seconds} s</td>\` +
        \`<td width="60%"><div class="bar" style="width: \${seconds * 14}%"></div></td></tr>\`,
    );
    table.innerHTML = "<tr><th>Crate</th><th>Time</th><th></th></tr>" + rows.join("");
  }
  table.addEventListener("click", () => {
    isByName = !isByName;
    draw();
  });
  draw();
`);

const shown: Scenario = {
  name: "page-file",
  about: "Writes a page with its files and shows it; green changes it",
  steps: [
    say("I put the times into a page of their own."),
    write(STYLE_PATH, STYLE),
    write(`${FOLDER}/mark.svg`, MARK),
    write(`${FOLDER}/build.js`, SCRIPT),
    write(PAGE_PATH, PAGE),
    use(create(PAGE_PATH, PAGE)),
    callHarness({ kind: "showPage", title: "Build time by crate", path: PAGE_PATH }),
    say(`The page is in \`${PAGE_PATH}\`. Write **green** for bars in another colour.`),
  ],
};

const green: Scenario = {
  name: "green",
  about: "Turns the bars of page-file green, in its file only",
  steps: [
    write(STYLE_PATH, GREEN_STYLE),
    use(edit(STYLE_PATH, STYLE, GREEN_STYLE)),
    say("The bars are green now."),
  ],
};

export const pageFile: Scenario[] = [shown, green];
