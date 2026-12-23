import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

const IDLE_TOOL = { kind: "execute", before: [], after: [] };

function asking(id: string, title: string): object[] {
  const tool = { ...IDLE_TOOL, title };

  return [
    { do: "ask", id, tool, finish: "completed" },
    { do: "await", id },
  ];
}

function marked(word: string): object {
  const acts = [
    { do: "say", text: `${word} begins.` },
    ...asking("first", `${word} command`),
    { do: "say", text: `${word} ends.` },
  ];

  return { about: `Says ${word} and asks once`, acts };
}

const failing = {
  about: "Asks once, then fails with a session that goes on",
  acts: [
    { do: "say", text: "Starting." },
    ...asking("first", "the command"),
    {
      do: "fail",
      failure: {
        kind: "agent",
        message: "The model is overloaded.",
        detail: "",
        sessionEnded: false,
      },
    },
  ],
};

const SCENES: Record<string, object> = {
  alpha: marked("alpha"),
  beta: marked("beta"),
  gamma: marked("gamma"),
  failing,
};

export async function writeScenes(folder: string): Promise<void> {
  await mkdir(folder, { recursive: true });

  for (const [name, scene] of Object.entries(SCENES)) {
    await writeFile(join(folder, `${name}.json`), JSON.stringify(scene));
  }
}
