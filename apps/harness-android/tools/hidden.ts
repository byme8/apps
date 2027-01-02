const LOOK_MS = 300;
const MARK = 'eval "host ';
const NOTHING = "eval";
const ANSWERS = ["let in", "refuse"];

type App = Bun.Subprocess<"pipe", "pipe", "inherit">;

const ASKED = `(() => {
  const asked = [...document.querySelectorAll('[role="alertdialog"]')]
    .find((one) => one.textContent.includes("Let this device in?"));
  return "host " + (asked ? [...asked.querySelectorAll("p")].slice(0, 2)
    .map((one) => one.textContent).join(", ") : "");
})()`;

function click(answer: string): string {
  return `[...document.querySelectorAll('[role="alertdialog"] button')]
    .find((one) => one.textContent.trim().toLowerCase() === "${answer}")?.click()`;
}

async function eachLine(from: AsyncIterable<Uint8Array>, hear: (line: string) => void) {
  const decoder = new TextDecoder();
  let said = "";

  for await (const part of from) {
    const lines = (said + decoder.decode(part, { stream: true })).split("\n");

    said = lines.pop() ?? "";
    lines.forEach(hear);
  }
}

function hearing(): (line: string) => void {
  let last = "";

  return (line: string) => {
    if (!line.startsWith(MARK)) {
      if (line.trim() !== NOTHING) {
        console.log(line);
      }

      return;
    }

    const asked = (JSON.parse(line.slice("eval ".length)) as string).slice("host ".length);

    if (asked && asked !== last) {
      console.log(`the Mac asks: Let this device in? ${asked}; type "let in" or "refuse"`);
    }

    last = asked;
  };
}

export function speakWith(app: App): void {
  const order = (line: string) => {
    app.stdin.write(`${line.replaceAll("\n", " ")}\n`);
    app.stdin.flush();
  };

  const obey = (line: string) => {
    const said = line.trim();

    order(ANSWERS.includes(said) ? `eval ${click(said)}` : line);
  };

  const look = setInterval(() => order(`eval ${ASKED}`), LOOK_MS);

  void app.exited.then(() => {
    clearInterval(look);
    process.stdin.destroy();
  });

  void eachLine(app.stdout, hearing());
  void eachLine(process.stdin, obey).catch(() => undefined);
}
